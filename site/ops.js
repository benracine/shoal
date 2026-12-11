/** Strategy board: bake the seed sweep into a readable comparison chart. */

const SERIES = [
  {
    id: "value_per_byte",
    label: "Value per byte",
    color: "#6abcc9",
    // median-of-medians picture error (m) at loss 0, 0.1, 0.3, 0.5
    values: [1189, 1188, 1191, 1193],
  },
  {
    id: "freshest_first",
    label: "Freshest-first",
    color: "#fbbf24",
    values: [1219, 1217, 1221, 1226],
  },
  {
    id: "round_robin",
    label: "Round-robin",
    color: "#94a3b8",
    values: [2208, 2166, 2129, 2039],
  },
];

const LOSSES = [0, 0.1, 0.3, 0.5];

function fmtMeters(v) {
  return `${Math.round(v).toLocaleString("en-US")} m`;
}

function fmtLoss(v) {
  return `${Math.round(v * 100)}%`;
}

function renderTable() {
  const body = document.getElementById("rows");
  if (!body) return;
  body.replaceChildren();
  for (let i = 0; i < LOSSES.length; i += 1) {
    const tr = document.createElement("tr");
    const cells = [
      fmtLoss(LOSSES[i]),
      ...SERIES.map((s) => s.values[i]),
    ];
    const nums = SERIES.map((s) => s.values[i]);
    const best = Math.min(...nums);
    cells.forEach((cell, idx) => {
      const td = document.createElement(idx === 0 ? "th" : "td");
      if (idx === 0) {
        td.scope = "row";
        td.textContent = cell;
      } else {
        td.textContent = fmtMeters(cell);
        if (cell === best) td.className = "win";
      }
      tr.append(td);
    });
    body.append(tr);
  }
}

function renderChart() {
  const host = document.getElementById("chart");
  if (!host) return;

  const W = 720;
  const H = 260;
  const pad = { l: 56, r: 18, t: 18, b: 36 };
  const all = SERIES.flatMap((s) => s.values);
  const yMin = 0;
  const yMax = Math.ceil(Math.max(...all) / 500) * 500;
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;

  const xAt = (i) => pad.l + (plotW * i) / (LOSSES.length - 1);
  const yAt = (v) => pad.t + plotH * (1 - (v - yMin) / (yMax - yMin));

  const parts = [];
  parts.push(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" role="presentation">`,
  );
  parts.push(
    `<rect x="0" y="0" width="${W}" height="${H}" fill="#12181f"/>`,
  );

  for (let tick = 0; tick <= yMax; tick += 500) {
    const y = yAt(tick);
    parts.push(
      `<line x1="${pad.l}" y1="${y}" x2="${W - pad.r}" y2="${y}" stroke="#222b36"/>`,
    );
    parts.push(
      `<text x="${pad.l - 8}" y="${y + 4}" text-anchor="end" fill="#8f9aa8" font-size="11" font-family="ui-sans-serif, system-ui, sans-serif">${tick}</text>`,
    );
  }

  LOSSES.forEach((loss, i) => {
    parts.push(
      `<text x="${xAt(i)}" y="${H - 12}" text-anchor="middle" fill="#8f9aa8" font-size="11" font-family="ui-sans-serif, system-ui, sans-serif">${fmtLoss(loss)}</text>`,
    );
  });

  for (const series of SERIES) {
    const d = series.values
      .map((v, i) => `${i === 0 ? "M" : "L"} ${xAt(i).toFixed(1)} ${yAt(v).toFixed(1)}`)
      .join(" ");
    parts.push(
      `<path d="${d}" fill="none" stroke="${series.color}" stroke-width="2.25"/>`,
    );
    series.values.forEach((v, i) => {
      parts.push(
        `<circle cx="${xAt(i)}" cy="${yAt(v)}" r="3.2" fill="${series.color}"/>`,
      );
    });
  }

  let legendX = pad.l;
  const legendY = 14;
  for (const series of SERIES) {
    parts.push(
      `<rect x="${legendX}" y="${legendY - 7}" width="10" height="10" fill="${series.color}"/>`,
    );
    parts.push(
      `<text x="${legendX + 14}" y="${legendY + 2}" fill="#e4e9ef" font-size="11" font-family="ui-sans-serif, system-ui, sans-serif">${series.label}</text>`,
    );
    legendX += 12 + series.label.length * 7 + 18;
  }

  parts.push(`</svg>`);
  host.innerHTML = parts.join("");
}

renderTable();
// Chart image is the checked-in SVG next to this page; keep renderChart for local tweaks.
if (document.getElementById("chart")) {
  renderChart();
}
