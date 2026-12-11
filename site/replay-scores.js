// Both players score the recorded frames, including the run not being drawn.
export const lossPatterns = ["partition", "independent"];

export function replayScores(run, frame, second) {
  const errors = frame[2].slice(0, 3).filter(row => row[3] !== null)
    .map(row => Math.hypot(row[3] - frame[0], row[4] - frame[1]))
    .sort((a, b) => a - b);
  const median = errors.length === 2 ? (errors[0] + errors[1]) / 2 : errors[errors.length >> 1];
  return {
    error: median === undefined ? "—" : (median / 1000).toFixed(2) + " km",
    missing: (3 - errors.length) + "/3",
    recovery: second < 2400 ? "Before reconnect" : run.recovery_s === null ? "Not recovered in this run" :
      second < 2400 + run.recovery_s ? "Not recovered yet" :
      run.recovery_s === 0 ? "Already recovered" : run.recovery_s + " s",
  };
}

export function scoreTable() {
  const cells = [...document.querySelectorAll("[data-mobile-score]")].map(cell => [
    cell, ...cell.dataset.mobileScore.split(" "),
  ]);
  return (mode, scores) => {
    for (const [cell, pattern, field] of cells) {
      if (pattern === mode && cell.textContent !== scores[field]) cell.textContent = scores[field];
    }
  };
}

export const gliderName = (index) => (index < 3 ? "W" : "E") + (index % 3 + 1);

// The replay groups contacts by sent_ms, not by the individual arrival clock.
export function firstNewWestSlot(run) {
  for (let i = 240; i < run.frames.length; i++) {
    const contacts = run.frames[i][3].filter(([from, to, delivered, count]) =>
      from >= 3 && to < 3 && delivered && count > 0);
    if (contacts.length) return {second: 10 * i, contacts};
  }
  return null;
}

export function frameDetail(recordings, pattern, second, index) {
  const run = recordings[pattern], frame = run.frames[Math.floor(second / 10)];
  const [x, y, depth, estimateX, estimateY] = frame[2][index];
  return {
    glider: {x, y, depth, estimateX, estimateY},
    plume: frame.slice(0, 2),
    delivered: frame[3].filter(contact => contact[2]).length,
    contributing: frame[2].slice(0, 3).flatMap((row, i) => row[3] === null ? [] : [gliderName(i)]),
    ...replayScores(run, frame, second),
  };
}
