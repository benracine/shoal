//! Scenario Lab HTTP service. The browser and API come from the same server.

#[expect(
    clippy::redundant_pub_crate,
    reason = "sibling modules in this binary use restricted visibility to satisfy unreachable_pub"
)]
mod jobs;
#[expect(
    clippy::redundant_pub_crate,
    reason = "sibling modules in this binary use restricted visibility to satisfy unreachable_pub"
)]
mod schema;

use core::error::Error;
use core::net::SocketAddr;
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;

use crate::jobs::{Failure, Lab};
use crate::schema::{RecordingRequest, Request};

/// Maximum JSON request size.
const MAX_REQUEST_BYTES: usize = 8_192;
/// Maximum size of an on-demand recording response.
const MAX_RECORDING_BYTES: u64 = 16_777_216;
/// Bind to IPv4 loopback unless the operator chooses otherwise.
const DEFAULT_ADDR: &str = "127.0.0.1:8787";

/// Starts the simulator service from the command line.
///
/// # Panics
/// Panics if Tokio cannot initialize its runtime.
#[tokio::main]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            #[expect(clippy::print_stderr, reason = "binary error path")]
            {
                eprintln!("Scenario Lab could not start: {err}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Starts the HTTP server.
///
/// # Errors
/// Returns address, bind, or server errors.
async fn serve() -> Result<(), Box<dyn Error>> {
    let selected = env::var("SHOAL_LAB_ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_owned());
    let addr: SocketAddr = selected.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let actual = listener.local_addr()?;
    #[expect(
        clippy::print_stderr,
        reason = "show the operator the selected address"
    )]
    {
        eprintln!("Scenario Lab: http://{actual}");
    }
    axum::serve(listener, router(Lab::start())).await?;
    Ok(())
}

/// Registers the static client assets and version-one API.
fn router(lab: Lab) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/lab.css", get(css))
        .route("/lab.js", get(js))
        .route("/api/runs", post(submit))
        .route("/api/runs/{id}", get(progress).delete(cancel))
        .route("/api/recording", post(recording))
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
        .with_state(lab)
}

/// Serves the embedded landing page.
async fn index() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}

/// Serves the embedded stylesheet.
async fn css() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../web/lab.css"),
    )
}

/// Serves the embedded client.
async fn js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../web/lab.js"),
    )
}

/// Identifies the accepted job and reports its first phase.
#[derive(Debug, Serialize)]
struct Accepted {
    /// Identifier to use in GET /api/runs/{id}.
    id: String,
    /// Phase at the admission boundary.
    status: &'static str,
}

/// Validates and enqueues the grid without waiting for simulation work.
///
/// # Errors
/// Rejects invalid, unavailable, or over-budget submissions.
async fn submit(
    State(lab): State<Lab>,
    input: Result<Json<Request>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = input.map_err(ApiError::json)?;
    let valid = request.validated().map_err(ApiError::invalid)?;
    let id = lab.submit(valid).map_err(ApiError::from)?;
    Ok((
        StatusCode::ACCEPTED,
        [(header::LOCATION, format!("/api/runs/{id}"))],
        Json(Accepted {
            id,
            status: "queued",
        }),
    ))
}

/// Retrieves one retained job, without caching a stale phase.
///
/// # Errors
/// Returns an error if the run is missing or unavailable.
async fn progress(
    State(lab): State<Lab>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let job = lab
        .get(&id)
        .map_err(ApiError::from)?
        .ok_or(ApiError::MISSING)?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(job)))
}

/// Requests cancellation without dropping a result that already finished.
///
/// # Errors
/// Returns an error if the run is unknown or the queue is unavailable.
async fn cancel(State(lab): State<Lab>, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    if lab.cancel(&id).map_err(ApiError::from)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::MISSING)
    }
}

/// Generates one exact run's replay on demand.
///
/// # Errors
/// Rejects invalid input and reports recorder failures or saturation.
async fn recording(
    State(lab): State<Lab>,
    input: Result<Json<RecordingRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = input.map_err(ApiError::json)?;
    let config = request.config().map_err(ApiError::invalid)?;
    let slot = Arc::clone(&lab.recording_slot)
        .try_acquire_owned()
        .map_err(ApiError::recording_busy)?;
    let filename = format!("attachment; filename=shoal-seed-{}.rrd", config.seed);
    let bytes = tokio::task::spawn_blocking(move || {
        let result = make_recording(&config);
        drop(slot);
        result
    })
    .await
    .map_err(ApiError::worker_error)?
    .map_err(ApiError::worker_error)?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
            (header::CONTENT_DISPOSITION, filename),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        bytes,
    ))
}

/// Uses the canonical simulator and recorder, with no user-selected filesystem path.
///
/// # Errors
/// Returns storage, recorder, or size-limit errors.
fn make_recording(config: &shoal_sim::Config) -> io::Result<Vec<u8>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("recording.rrd");
    shoal_sim::record(&shoal_sim::run(config), &path).map_err(io::Error::other)?;
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    let size = file
        .take(MAX_RECORDING_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if u64::try_from(size).map_err(io::Error::other)? > MAX_RECORDING_BYTES {
        return Err(io::Error::other("recording exceeded size limit"));
    }
    Ok(bytes)
}

/// Small, predictable error envelope.
#[derive(Clone, Copy, Debug)]
struct ApiError(StatusCode, &'static str);

impl ApiError {
    /// Request was well formed but violated a configuration rule.
    const fn invalid(message: &'static str) -> Self {
        Self(StatusCode::BAD_REQUEST, message)
    }

    /// The recording semaphore is at capacity.
    const fn recording_busy(_err: tokio::sync::TryAcquireError) -> Self {
        Self(
            StatusCode::TOO_MANY_REQUESTS,
            "A recording is already being made.",
        )
    }

    /// Redacts worker and internal storage details at the HTTP boundary.
    fn worker_error<E: Error>(err: E) -> Self {
        drop(err);
        Self::UNAVAILABLE
    }

    /// Missing jobs may have aged out or belonged to a prior process.
    const MISSING: Self = Self(StatusCode::NOT_FOUND, "This run is no longer available.");

    /// The service failed to complete work.
    const UNAVAILABLE: Self = Self(
        StatusCode::SERVICE_UNAVAILABLE,
        "The simulator could not complete the request.",
    );

    /// Keep Axum's status for malformed JSON and oversized bodies.
    fn json(rejection: JsonRejection) -> Self {
        let status = rejection.status();
        drop(rejection);
        let message = if status == StatusCode::PAYLOAD_TOO_LARGE {
            "Request body is larger than 8 KiB."
        } else {
            "Send JSON with a known preset and valid field types."
        };
        Self(status, message)
    }
}

impl From<Failure> for ApiError {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Full => Self(
                StatusCode::TOO_MANY_REQUESTS,
                "The queue is full; try again when a run finishes.",
            ),
            Failure::Unavailable => Self::UNAVAILABLE,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        #[derive(Serialize)]
        struct Details {
            /// Human-readable reason the request could not be fulfilled.
            error: &'static str,
        }
        (self.0, Json(Details { error: self.1 })).into_response()
    }
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::missing_panics_doc,
        reason = "test helpers panic on assertion failure"
    )]
    #![expect(
        clippy::default_numeric_fallback,
        reason = "serde_json test inputs are wire-format fixtures"
    )]
    use core::time::Duration;

    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode};
    use axum::response::Response;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::{Lab, router};

    /// Calls the real HTTP router without an open network socket.
    async fn http(app: &Router, method: Method, path: &str, body: Option<Value>) -> Response {
        let body = body.map_or_else(Body::empty, |value| Body::from(value.to_string()));
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .body(body)
            .expect("test request");
        app.clone().oneshot(request).await.expect("router response")
    }

    /// Decodes a response and checks its status.
    async fn decode(response: Response, status: StatusCode) -> Value {
        assert_eq!(response.status(), status, "HTTP status");
        let bytes = to_bytes(response.into_body(), 262_144)
            .await
            .expect("response bytes");
        serde_json::from_slice(&bytes).expect("JSON response")
    }

    /// Admits a job, then follows the polling API to its result.
    async fn await_result(app: &Router, input: Value) -> Value {
        let accepted = http(app, Method::POST, "/api/runs", Some(input)).await;
        let path = accepted
            .headers()
            .get("location")
            .expect("job route")
            .to_str()
            .expect("ASCII")
            .to_owned();
        let job = decode(accepted, StatusCode::ACCEPTED).await;
        assert_eq!(job["status"], "queued", "initial phase");
        let result = tokio::time::timeout(Duration::from_secs(20), async {
            loop {
                let response = http(app, Method::GET, &path, None).await;
                let report = decode(response, StatusCode::OK).await;
                match report["status"].as_str() {
                    Some("queued" | "running") => (),
                    Some("complete") => break report,
                    other => panic!("unexpected job state {other:?}"),
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        });
        result.await.expect("job completes")
    }

    /// Makes an async runtime for tests that also carry trace markers.
    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("test runtime")
    }

    /// @relation(R6.3, scope=function)
    #[test]
    fn delete_cancels_a_retained_batch_without_returning_partial_rows() {
        runtime().block_on(async {
            let app = router(Lab::start());
            let input = json!({
                "preset": "reference",
                "seeds": [1, 2, 3, 4, 5, 6],
                "loss_percent": [0, 30],
                "strategies": ["round_robin"]
            });
            let submitted = http(&app, Method::POST, "/api/runs", Some(input)).await;
            assert_eq!(submitted.status(), StatusCode::ACCEPTED, "submitted run");
            let route = submitted.headers()["location"].to_str().expect("location");
            assert_eq!(
                http(&app, Method::DELETE, route, None).await.status(),
                StatusCode::NO_CONTENT,
                "cancel accepted"
            );
            let cancelled =
                tokio::time::timeout(Duration::from_secs(20), cancelled_run(&app, route))
                    .await
                    .expect("cancelled in time");
            assert!(
                cancelled.get("batch").is_none(),
                "a stopped run does not publish partial rows"
            );
            assert_eq!(
                http(&app, Method::DELETE, route, None).await.status(),
                StatusCode::NO_CONTENT,
                "repeat cancellation is harmless"
            );
        });
    }

    /// Polls the retained run until cancellation completes.
    async fn cancelled_run(app: &Router, route: &str) -> Value {
        loop {
            let value = decode(http(app, Method::GET, route, None).await, StatusCode::OK).await;
            if value["status"] == "cancelled" {
                return value;
            }
            assert_eq!(value["status"], "cancelling", "running case must stop");
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }

    /// @relation(R6.1, scope=function)
    #[test]
    fn http_batch_is_repeatable_and_reports_all_cases() {
        runtime().block_on(async {
            let app = router(Lab::start());
            let input = json!({
                "preset": "quick", "seeds": [17, 5], "loss_percent": [30, 0],
                "strategies": ["value_per_byte"]
            });
            let first = await_result(&app, input.clone()).await;
            let second = await_result(&app, input).await;
            assert_eq!(first, second, "result is deterministic");
            assert_eq!(first["batch"]["duration_s"], 3_600, "resolved preset");
            let rows = first["batch"]["rows"].as_array().expect("result rows");
            let keys: Vec<_> = rows
                .iter()
                .map(|row| (&row["seed"], &row["loss_percent"]))
                .collect();
            assert_eq!(
                keys,
                [
                    (&json!(5), &json!(0)),
                    (&json!(5), &json!(30)),
                    (&json!(17), &json!(0)),
                    (&json!(17), &json!(30))
                ],
                "canonical grid order"
            );
            assert!(
                rows.iter()
                    .all(|row| row["digest"].as_str().is_some_and(|s| s.len() == 16)),
                "event-log hashes"
            );
        });
    }

    /// @relation(R6.2, scope=function)
    #[test]
    fn rejects_duplicate_over_budget_and_oversized_requests() {
        runtime().block_on(async {
        let app = router(Lab::start());
        for (input, status) in [
            (json!({"preset":"quick","seeds":[1,1],"loss_percent":[0],"strategies":["freshest_first"]}), StatusCode::BAD_REQUEST),
            (json!({"preset":"quick","seeds":[1],"loss_percent":[101],"strategies":["freshest_first"]}), StatusCode::BAD_REQUEST),
            (json!({"preset":"reference","seeds":[1,2,3,4,5,6,7],"loss_percent":[0,30],"strategies":["freshest_first"]}), StatusCode::BAD_REQUEST),
            (json!({"preset":"quick","seeds":vec![1; 9_000],"loss_percent":[0],"strategies":["freshest_first"]}), StatusCode::PAYLOAD_TOO_LARGE),
        ] {
            let bad = http(&app, Method::POST, "/api/runs", Some(input)).await;
            assert!(decode(bad, status).await["error"].is_string(), "error explanation");
        }
        let missing = http(&app, Method::GET, "/api/runs/unknown", None).await;
        assert_eq!(missing.status(), StatusCode::NOT_FOUND, "missing job");
        });
    }

    /// The selected configuration generates an actual Rerun file.
    #[tokio::test]
    async fn recording_download_has_rrd_signature() {
        let app = router(Lab::start());
        let input =
            json!({"preset":"quick","seed":5,"loss_percent":30,"strategy":"freshest_first"});
        let res = http(&app, Method::POST, "/api/recording", Some(input)).await;
        assert_eq!(res.status(), StatusCode::OK, "download status");
        assert_eq!(
            res.headers().get("content-disposition").expect("filename"),
            "attachment; filename=shoal-seed-5.rrd",
            "filename"
        );
        let bytes = to_bytes(res.into_body(), 16_777_216)
            .await
            .expect("bounded recording");
        assert!(bytes.starts_with(b"RRF2"), "Rerun container signature");
    }
}
