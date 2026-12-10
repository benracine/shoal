//! In-memory job queue. CPU work lives on Tokio's blocking pool, not the HTTP runtime.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::sync::{Mutex as AsyncMutex, Semaphore, mpsc};

use crate::schema::{Batch, Request};

/// Maximum admitted unfinished batches, including the two running.
const MAX_PENDING: usize = 6;
/// Maximum retained jobs, including those running or queued.
const MAX_HISTORY: usize = 32;
/// Number of workers to start.
const WORKERS: usize = 2;

/// Shared state for the HTTP router.
#[derive(Clone, Debug)]
pub(super) struct Lab {
    /// Job metadata and results, locked only for short synchronous calls.
    store: Arc<Mutex<Store>>,
    /// Admission into the worker queue.
    sender: mpsc::Sender<Work>,
    /// One additional lane for on-demand Rerun recordings.
    pub(super) recording_slot: Arc<Semaphore>,
    /// Per-process prefix; old browser links must not alias jobs after restart.
    epoch: u128,
}

/// Retained jobs and monotonically increasing count.
#[derive(Debug, Default)]
struct Store {
    /// Latest assigned sequence number.
    sequence: u64,
    /// Jobs ordered by admission time.
    jobs: BTreeMap<u64, Job>,
}

/// A job submitted to a worker.
#[derive(Debug)]
struct Work {
    /// Place to publish the result.
    id: u64,
    /// Validated input grid.
    request: Request,
}

/// Why a job could not be admitted or read.
#[derive(Clone, Copy, Debug)]
pub(super) enum Failure {
    /// All work slots are occupied.
    Full,
    /// A worker or the job store failed.
    Unavailable,
}

/// Client-visible state.
#[derive(Clone, Debug, Serialize)]
struct Job {
    /// Input needed to reopen the job after a reload.
    request: Request,
    /// Current phase or results.
    #[serde(flatten)]
    state: Phase,
}

/// Current phase of a retained job.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Phase {
    /// Waiting for a worker.
    Queued,
    /// Computing the grid.
    Running,
    /// Complete.
    Complete {
        /// Rows and resolved configuration.
        batch: Batch,
    },
    /// A blocking task failed.
    Failed,
}

impl Phase {
    /// Whether the job can still occupy work resources.
    const fn pending(&self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }
}

impl Lab {
    /// Constructs the service and starts two workers.
    pub(super) fn start() -> Self {
        let (lab, receiver) = Self::queue();
        let receiver = Arc::new(AsyncMutex::new(receiver));
        for _ in 0..WORKERS {
            let task = tokio::spawn(worker(Arc::clone(&lab.store), Arc::clone(&receiver)));
            drop(task);
        }
        lab
    }

    /// Constructs a queue with no consumers (also useful for testing admission).
    fn queue() -> (Self, mpsc::Receiver<Work>) {
        let (sender, receiver) = mpsc::channel(MAX_PENDING);
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let lab = Self {
            sender,
            store: Arc::new(Mutex::new(Store::default())),
            recording_slot: Arc::new(Semaphore::new(1)),
            epoch,
        };
        (lab, receiver)
    }

    /// Retains a job and attempts to enqueue it without blocking the caller.
    ///
    /// # Errors
    /// Returns an error when the queue has no room or is unavailable.
    pub(super) fn submit(&self, request: Request) -> Result<String, Failure> {
        let mut store = self.store.lock().map_err(|err| {
            drop(err);
            Failure::Unavailable
        })?;
        if store
            .jobs
            .values()
            .filter(|job| job.state.pending())
            .count()
            >= MAX_PENDING
        {
            return Err(Failure::Full);
        }
        let id = store.sequence.checked_add(1).ok_or(Failure::Unavailable)?;
        self.sender
            .try_send(Work {
                id,
                request: request.clone(),
            })
            .map_err(|err| match err {
                mpsc::error::TrySendError::Full(_) => Failure::Full,
                mpsc::error::TrySendError::Closed(_) => Failure::Unavailable,
            })?;
        store.sequence = id;
        store.retain(id, request);
        drop(store);
        Ok(format!("{:x}-{id}", self.epoch))
    }

    /// Returns the current state for a valid ID on this process.
    ///
    /// # Errors
    /// Returns an error if the job store is unavailable.
    pub(super) fn get(&self, id: &str) -> Result<Option<impl Serialize + use<>>, Failure> {
        let seq = id.split_once('-').and_then(|(epoch, sequence)| {
            let received = u128::from_str_radix(epoch, 16).ok()?;
            (received == self.epoch)
                .then(|| sequence.parse::<u64>().ok())
                .flatten()
        });
        let Some(seq) = seq else { return Ok(None) };
        let store = self.store.lock().map_err(|err| {
            drop(err);
            Failure::Unavailable
        })?;
        Ok(store.jobs.get(&seq).cloned())
    }
}

impl Store {
    /// Evicts the oldest finished record if needed, then saves the new job.
    fn retain(&mut self, id: u64, request: Request) {
        if self.jobs.len() >= MAX_HISTORY
            && let Some(old) = self
                .jobs
                .iter()
                .find(|(_, job)| !job.state.pending())
                .map(|(old_id, _)| *old_id)
        {
            drop(self.jobs.remove(&old));
        }
        drop(self.jobs.insert(
            id,
            Job {
                request,
                state: Phase::Queued,
            },
        ));
    }

    /// Sets the phase of a retained job.
    fn transition(&mut self, id: u64, state: Phase) {
        if let Some(job) = self.jobs.get_mut(&id) {
            job.state = state;
        }
    }
}

/// Runs jobs until the sender closes, keeping only one receiver lock at a time.
async fn worker(store: Arc<Mutex<Store>>, receiver: Arc<AsyncMutex<mpsc::Receiver<Work>>>) {
    loop {
        let work = { receiver.lock().await.recv().await };
        let Some(Work { id, request }) = work else {
            break;
        };
        if let Ok(mut data) = store.lock() {
            data.transition(id, Phase::Running);
        }
        let state = tokio::task::spawn_blocking(move || request.compute())
            .await
            .map_or(Phase::Failed, |batch| Phase::Complete { batch });
        if let Ok(mut data) = store.lock() {
            data.transition(id, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Lab, MAX_PENDING};
    use crate::schema::{Packing, Preset, Request};

    /// @relation(R6.2, scope=function)
    /// # Panics
    /// Panics if admission exceeds the bound.
    #[test]
    fn queue_stops_at_the_admission_limit() {
        let (lab, _receiver) = Lab::queue();
        let request = Request {
            preset: Preset::Quick,
            seeds: vec![1],
            loss_percent: vec![10],
            strategies: vec![Packing::RoundRobin],
        };
        for _ in 0..MAX_PENDING {
            assert!(
                lab.submit(request.clone()).is_ok(),
                "slot should be available"
            );
        }
        assert!(
            matches!(lab.submit(request), Err(super::Failure::Full)),
            "full queue should reject"
        );
    }
}
