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
    recovery: second < 2400 ? "—" : run.recovery_s === null ? "Not reached" :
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
