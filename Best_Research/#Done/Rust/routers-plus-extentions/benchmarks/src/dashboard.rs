use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn dashboard_output_path() -> PathBuf
{
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    return manifest_dir.join("results").join("dashboard.html");
}

pub fn metrics_json_path() -> PathBuf
{
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    return manifest_dir.join("results").join("extreme_metrics.json");
}

pub fn save_history_snapshot(metrics_json: &str) -> io::Result<(PathBuf, PathBuf)>
{
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let history_dir = manifest_dir.join("results").join("history");
    fs::create_dir_all(&history_dir)?;

    let mut next_number: usize = 1;
    loop
    {
        let prefix = format!("run-{next_number:03}");
        let mut already_exists = false;
        if let Ok(entries) = fs::read_dir(&history_dir)
        {
            for entry in entries
            {
                let Ok(dir_entry) = entry
                else
                {
                    continue;
                };
                let name = dir_entry.file_name();
                if name.to_string_lossy().starts_with(&prefix)
                {
                    already_exists = true;
                    break;
                }
            }
        }
        if !already_exists
        {
            let json_path = history_dir.join(format!("{prefix}.json"));
            let html_path = history_dir.join(format!("{prefix}.html"));
            fs::write(&json_path, metrics_json)?;
            write_dashboard_html(&html_path, metrics_json)?;
            return Ok((json_path, html_path));
        }
        next_number += 1;
    }
}

/// Regenerates `benchmarks/results/dashboard.html` from the existing `extreme_metrics.json`.
pub fn generate_dashboard_from_saved_json() -> io::Result<PathBuf>
{
    let json_path = metrics_json_path();
    let json_text = fs::read_to_string(&json_path)?;
    let out_path = dashboard_output_path();
    write_dashboard_html(&out_path, &json_text)?;
    return Ok(out_path);
}

/// Writes a self-contained, offline-ready HTML dashboard embedding `metrics_json`.
pub fn write_dashboard_html(output_path: &Path, metrics_json: &str) -> io::Result<()>
{
    if let Some(parent) = output_path.parent()
    {
        fs::create_dir_all(parent)?;
    }

    let html = HTML_TEMPLATE.replace("__METRICS_JSON__", metrics_json);
    return fs::write(output_path, html);
}

const HTML_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Router Extreme Benchmarks — Traffic Graphs &amp; Multi-Million Scale</title>
  <style>
    :root {
      --bg: #0b0f19;
      --card: #121826;
      --surface: #0f1523;
      --border: #253047;
      --fg: #e5e7eb;
      --muted: #94a3b8;
      --primary: #6366f1;
      --primary-fg: #ffffff;
      --v2: #10b981;
      --v3: #3b82f6;
      --v1: #f59e0b;
      --danger: #ef4444;
    }
    [data-theme="light"] {
      --bg: #f8fafc;
      --card: #ffffff;
      --surface: #f1f5f9;
      --border: #cbd5e1;
      --fg: #0f172a;
      --muted: #475569;
      --primary: #4f46e5;
      --primary-fg: #ffffff;
      --v2: #059669;
      --v3: #2563eb;
      --v1: #d97706;
      --danger: #dc2626;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      background: var(--bg);
      color: var(--fg);
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      font-size: 14px;
      line-height: 1.5;
    }
    .container { max-width: 1280px; margin: 0 auto; padding: 24px 20px 48px; display: flex; flex-direction: column; gap: 20px; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; }
    header { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: 12px; padding-bottom: 16px; border-bottom: 1px solid var(--border); }
    h1 { margin: 4px 0 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
    h2 { margin: 0; font-size: 17px; font-weight: 600; }
    .subtitle { margin: 4px 0 0; font-size: 12px; color: var(--muted); }
    .pill-row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
    .pill { padding: 5px 10px; border-radius: 8px; background: var(--card); border: 1px solid var(--border); font-size: 12px; color: var(--fg); }
    button {
      cursor: pointer;
      font: inherit;
      font-size: 12px;
      padding: 6px 12px;
      border-radius: 8px;
      border: 1px solid var(--border);
      background: var(--surface);
      color: var(--fg);
      transition: opacity 0.15s ease;
    }
    button:hover { opacity: 0.88; }
    button.active { background: var(--primary); color: var(--primary-fg); border-color: var(--primary); font-weight: 600; }
    .kpi-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 14px; }
    .two-col { display: grid; grid-template-columns: repeat(auto-fit, minmax(380px, 1fr)); gap: 20px; }
    .three-col { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 14px; }
    .card { background: var(--card); border: 1px solid var(--border); border-radius: 12px; overflow: hidden; }
    .card-pad { padding: 18px 20px; display: flex; flex-direction: column; gap: 14px; }
    .card-head { padding: 16px 20px; border-bottom: 1px solid var(--border); display: flex; flex-direction: column; gap: 12px; }
    .row-between { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
    .kpi-val { font-size: 24px; font-weight: 700; margin: 4px 0; }
    .kpi-unit { font-size: 13px; font-weight: 400; color: var(--muted); }
    .tabs { display: flex; gap: 8px; overflow-x: auto; padding-bottom: 2px; }
    .btn-group { display: inline-flex; border: 1px solid var(--border); border-radius: 8px; overflow: hidden; }
    .btn-group button { border: none; border-radius: 0; border-right: 1px solid var(--border); }
    .btn-group button:last-child { border-right: none; }
    .legend-row { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px; font-size: 12px; }
    .legend-items { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; }
    .legend-item { display: inline-flex; align-items: center; gap: 6px; cursor: pointer; user-select: none; }
    .swatch { width: 11px; height: 11px; border-radius: 3px; display: inline-block; }
    .dash-swatch { width: 14px; border-top: 2px dashed var(--muted); display: inline-block; }
    canvas { width: 100%; display: block; }
    .table-wrap { overflow-x: auto; border: 1px solid var(--border); border-radius: 8px; }
    table { width: 100%; border-collapse: collapse; font-size: 12px; }
    th, td { padding: 8px 12px; text-align: right; border-bottom: 1px solid var(--border); }
    th:first-child, td:first-child { text-align: left; }
    thead th { background: var(--surface); color: var(--muted); font-weight: 600; }
    tbody tr:last-child td { border-bottom: none; }
    .mini-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 10px; }
    .mini-box { padding: 10px 12px; border-radius: 8px; background: var(--surface); border: 1px solid var(--border); font-size: 12px; }
    .mini-box .big { font-size: 15px; font-weight: 700; margin: 2px 0; }
    .muted { color: var(--muted); }
    .danger { color: var(--danger); font-weight: 700; }
    .dispatch-grid { display: grid; grid-template-columns: 2fr 1fr; gap: 16px; align-items: start; }
    @media (max-width: 860px) { .dispatch-grid { grid-template-columns: 1fr; } }
  </style>
</head>
<body>
  <div class="container">
    <header>
      <div>
        <div class="mono subtitle">RUST ROUTER BENCHMARKS • --RELEASE (OPT-LEVEL=3) • 500-ROUTE ZIPFIAN API</div>
        <h1>Extreme Traffic Graphs &amp; Multi-Million Request Benchmarks</h1>
      </div>
      <div class="pill-row">
        <span id="total-reqs-pill" class="pill mono"></span>
        <span class="pill mono">250ms buckets</span>
        <button id="theme-toggle">Light Mode</button>
      </div>
    </header>

    <section id="kpi-cards" class="kpi-grid"></section>

    <section class="card">
      <div class="card-head">
        <div class="row-between">
          <div>
            <h2>Suite 2 — Known Production Traffic Graphs (Live TCP)</h2>
            <p id="graph-subtitle" class="subtitle"></p>
          </div>
          <div class="pill-row">
            <span class="subtitle">Metric:</span>
            <div class="btn-group">
              <button data-metric="rps" class="metric-btn active">Throughput (req/s)</button>
              <button data-metric="p50" class="metric-btn">p50 (µs)</button>
              <button data-metric="p99" class="metric-btn">p99 (µs)</button>
              <button data-metric="err" class="metric-btn">Errors</button>
            </div>
          </div>
        </div>

        <div id="graph-tabs" class="tabs"></div>

        <div class="legend-row">
          <div class="legend-items">
            <label class="legend-item mono"><input type="checkbox" class="series-toggle" data-series="02-std-optimized" checked /><span class="swatch" style="background:var(--v2)"></span>02-std-optimized</label>
            <label class="legend-item mono"><input type="checkbox" class="series-toggle" data-series="03-tokio-hyper" checked /><span class="swatch" style="background:var(--v3)"></span>03-tokio-hyper</label>
            <label class="legend-item mono"><input type="checkbox" class="series-toggle" data-series="01-original" checked /><span class="swatch" style="background:var(--v1)"></span>01-original (capped)</label>
            <label class="legend-item"><input type="checkbox" id="toggle-load-shape" checked /><span class="dash-swatch"></span><span class="muted">Target Concurrency</span></label>
          </div>
          <div id="hover-readout" class="mono muted">Hover chart to inspect exact 250ms bucket values</div>
        </div>
      </div>

      <div class="card-pad">
        <canvas id="traffic-canvas" style="height: 320px;"></canvas>
        <div class="table-wrap">
          <table class="mono">
            <thead>
              <tr>
                <th>Version</th>
                <th>Total Reqs</th>
                <th>Avg req/s</th>
                <th>Peak req/s</th>
                <th>p50 µs</th>
                <th>p95 µs</th>
                <th>p99 µs</th>
                <th>Errors</th>
              </tr>
            </thead>
            <tbody id="graph-table-body"></tbody>
          </table>
        </div>
      </div>
    </section>

    <section class="two-col">
      <div class="card card-pad">
        <div class="row-between">
          <div>
            <h2>Suite 3A — 1M Live HTTP/1.1 Keep-Alive</h2>
            <p class="subtitle">64 clients, 1 req/RTT, 500-route Zipfian API</p>
          </div>
          <span class="pill mono">1M live TCP</span>
        </div>
        <canvas id="endurance-1m-canvas" style="height: 220px;"></canvas>
        <div id="endurance-1m-cards" class="mini-grid mono"></div>
      </div>

      <div class="card card-pad">
        <div class="row-between">
          <div>
            <h2>Suite 3B — 2M Live HTTP/1.1 Pipelined</h2>
            <p class="subtitle">64 clients, pipeline depth 16, 500-route Zipfian API</p>
          </div>
          <span class="pill mono">2M live TCP</span>
        </div>
        <canvas id="endurance-2m-canvas" style="height: 220px;"></canvas>
        <div id="endurance-2m-cards" class="mini-grid mono"></div>
      </div>
    </section>

    <section class="card card-pad">
      <div class="row-between">
        <div>
          <h2>Suite 1 — In-Process Route Scaling &amp; All-Core 20M Flood</h2>
          <p class="subtitle">Compressed radix tree + HttpMethod + TypeIdHasher stay O(path length) while linear scan collapses</p>
        </div>
        <button id="toggle-log-scale" class="mono">Scale: Log</button>
      </div>
      <div class="dispatch-grid">
        <canvas id="dispatch-canvas" style="height: 250px;"></canvas>
        <div id="dispatch-summary" class="mono" style="display:flex;flex-direction:column;gap:10px;"></div>
      </div>
    </section>
  </div>

  <script>
    const RAW = __METRICS_JSON__;

    const GRAPH_META = {
      ramp_up: { label: "1. Step Ramp-Up", subtitle: "Staircase concurrency ramp: 1 → 4 → 16 → 64 → 128 → 256 clients (1.5s per step)." },
      flash_crowd: { label: "2. Flash Crowd Spike", subtitle: "Baseline 8 → sudden 16× spike to 128 → 48-client aftershock → recovery to 8." },
      diurnal_wave: { label: "3. Diurnal 24h Wave", subtitle: "Smooth sin²(t) daily curve rising from 4 → 96 → 4 clients over 10s." },
      sawtooth_cron: { label: "4. Sawtooth Cron", subtitle: "4 periodic sharp bursts jumping to 96 clients and decaying back to 4 every 2s." },
      slowloris_attack: { label: "5. Slowloris Attack", subtitle: "16 active fast clients while 32 stalled partial-header sockets attack at t = 1.5s..4.5s." }
    };

    const state = {
      graphId: "ramp_up",
      metric: "rps",
      visible: { "01-original": true, "02-std-optimized": true, "03-tokio-hyper": true },
      showLoadShape: true,
      hoverIdx: -1,
      logScale: true
    };

    function colors() {
      const s = getComputedStyle(document.documentElement);
      const g = (k) => s.getPropertyValue(k).trim();
      return { fg: g("--fg"), muted: g("--muted"), border: g("--border"), v1: g("--v1"), v2: g("--v2"), v3: g("--v3"), danger: g("--danger") };
    }

    function fmtNum(n) {
      if (n >= 1e6) return (n / 1e6).toFixed(2) + "M";
      if (n >= 1e3) return (n / 1e3).toFixed(1) + "k";
      return String(Math.round(n));
    }

    function setupCanvas(canvas) {
      const rect = canvas.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      canvas.width = Math.max(1, Math.floor(rect.width * dpr));
      canvas.height = Math.max(1, Math.floor(rect.height * dpr));
      const ctx = canvas.getContext("2d");
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      return { ctx, w: rect.width, h: rect.height };
    }

    function renderHeaderAndKpis() {
      let total = 0;
      for (const d of RAW.dispatch) total += d.total_requests;
      for (const g of RAW.graphs) total += g.total_requests;
      for (const e of RAW.endurance) total += e.completed_requests;
      document.getElementById("total-reqs-pill").textContent = (total / 1e6).toFixed(1) + "M total requests tested";

      const parallel = RAW.dispatch.filter((d) => d.threads > 1);
      const bestPar = parallel.reduce((a, b) => (b.req_per_sec > a.req_per_sec ? b : a), parallel[0]);
      const pipV2 = RAW.endurance.find((e) => e.test_id === "two_million_pipelined" && e.version === "02-std-optimized");
      const pipV3 = RAW.endurance.find((e) => e.test_id === "two_million_pipelined" && e.version === "03-tokio-hyper");
      const kaV2 = RAW.endurance.find((e) => e.test_id === "million_keep_alive" && e.version === "02-std-optimized");
      const kaV3 = RAW.endurance.find((e) => e.test_id === "million_keep_alive" && e.version === "03-tokio-hyper");
      const r1002Orig = RAW.dispatch.find((d) => d.routes === 1002 && d.version === "01-original");
      const r1002Best = RAW.dispatch.filter((d) => d.routes === 1002 && d.version !== "01-original")
        .reduce((a, b) => (b.req_per_sec > a.req_per_sec ? b : a));

      const kpis = [
        {
          title: `All-Core ${bestPar.threads}T Flood (${fmtNum(bestPar.total_requests)} reqs)`,
          val: fmtNum(bestPar.req_per_sec),
          unit: "req/s",
          sub: `${bestPar.version} in ${bestPar.duration_secs.toFixed(2)}s`
        },
        {
          title: "2M Live TCP Pipelined (depth 16)",
          val: Math.round(pipV2.sustained_rps).toLocaleString(),
          unit: "req/s",
          sub: `Peak ${fmtNum(pipV2.peak_rps)}/s (02-std) • ${fmtNum(pipV3.sustained_rps)}/s, p99 ${pipV3.p99_us}µs (03-hyper)`
        },
        {
          title: "1M Live TCP Keep-Alive (64 clients)",
          val: Math.round(kaV2.sustained_rps).toLocaleString(),
          unit: "req/s",
          sub: `${kaV2.duration_secs.toFixed(2)}s (02-std) • ${kaV3.duration_secs.toFixed(2)}s (03-hyper) • 0 errors`
        },
        {
          title: "Route Scaling Speedup (1,002 routes)",
          val: Math.round(r1002Orig.nanos_per_req / r1002Best.nanos_per_req).toLocaleString() + "x",
          unit: "",
          sub: `${Math.round(r1002Best.nanos_per_req)} ns vs ${Math.round(r1002Orig.nanos_per_req).toLocaleString()} ns linear`
        }
      ];

      const kpiEl = document.getElementById("kpi-cards");
      kpiEl.innerHTML = "";
      for (const k of kpis) {
        const div = document.createElement("div");
        div.className = "card card-pad";
        div.style.gap = "4px";
        div.innerHTML = `<div class="subtitle" style="margin:0">${k.title}</div><div class="kpi-val mono">${k.val} <span class="kpi-unit">${k.unit}</span></div><div class="subtitle" style="margin:0">${k.sub}</div>`;
        kpiEl.appendChild(div);
      }
    }

    function renderTabs() {
      const tabs = document.getElementById("graph-tabs");
      tabs.innerHTML = "";
      for (const id of Object.keys(GRAPH_META)) {
        const btn = document.createElement("button");
        btn.className = id === state.graphId ? "active" : "";
        btn.textContent = GRAPH_META[id].label;
        btn.addEventListener("click", () => {
          state.graphId = id;
          state.hoverIdx = -1;
          renderAll();
        });
        tabs.appendChild(btn);
      }
      document.querySelectorAll(".metric-btn").forEach((b) => {
        b.className = "metric-btn" + (b.dataset.metric === state.metric ? " active" : "");
      });
      document.getElementById("graph-subtitle").textContent = GRAPH_META[state.graphId].subtitle;
    }

    function renderTable() {
      const c = colors();
      const cmap = { "01-original": c.v1, "02-std-optimized": c.v2, "03-tokio-hyper": c.v3 };
      const runs = RAW.graphs.filter((g) => g.graph_id === state.graphId);
      const tbody = document.getElementById("graph-table-body");
      tbody.innerHTML = "";
      for (const r of runs) {
        const tr = document.createElement("tr");
        tr.innerHTML = `
          <td><span class="swatch" style="background:${cmap[r.version]};margin-right:8px;vertical-align:middle"></span><strong>${r.version}</strong></td>
          <td>${r.total_requests.toLocaleString()}</td>
          <td><strong>${Math.round(r.avg_rps).toLocaleString()}</strong></td>
          <td>${Math.round(r.peak_rps).toLocaleString()}</td>
          <td>${r.p50_us.toLocaleString()}</td>
          <td>${r.p95_us.toLocaleString()}</td>
          <td>${r.p99_us.toLocaleString()}</td>
          <td class="${r.total_errors > 0 ? 'danger' : ''}">${r.total_errors.toLocaleString()}</td>
        `;
        tbody.appendChild(tr);
      }
    }

    function drawTrafficChart() {
      const canvas = document.getElementById("traffic-canvas");
      const { ctx, w, h } = setupCanvas(canvas);
      const c = colors();
      const cmap = { "01-original": c.v1, "02-std-optimized": c.v2, "03-tokio-hyper": c.v3 };

      const runs = RAW.graphs.filter((g) => g.graph_id === state.graphId);
      const visible = runs.filter((g) => state.visible[g.version]);
      const refRun = runs.find((g) => g.version === "03-tokio-hyper") || runs[0];
      const n = refRun.buckets.length;
      const pad = { top: 20, right: 54, bottom: 32, left: 66 };
      const plotW = w - pad.left - pad.right;
      const plotH = h - pad.top - pad.bottom;

      ctx.clearRect(0, 0, w, h);

      let maxVal = 10;
      for (const run of visible) {
        for (const b of run.buckets) {
          const v = b[state.metric] || 0;
          if (v > maxVal) maxVal = v;
        }
      }
      maxVal *= 1.12;

      let maxClients = 1;
      for (const b of refRun.buckets) if (b.c > maxClients) maxClients = b.c;

      const xFor = (i) => pad.left + (i / Math.max(1, n - 1)) * plotW;
      const yFor = (v) => pad.top + plotH - (v / maxVal) * plotH;
      const yCli = (cl) => pad.top + plotH - (cl / (maxClients * 1.12)) * plotH;

      if (state.graphId === "slowloris_attack") {
        const x1 = xFor(6), x2 = xFor(17);
        ctx.save();
        ctx.fillStyle = c.danger;
        ctx.globalAlpha = 0.12;
        ctx.fillRect(x1, pad.top, x2 - x1, plotH);
        ctx.globalAlpha = 0.9;
        ctx.font = "12px monospace";
        ctx.fillText("32 Slowloris Attack Sockets", x1 + 8, pad.top + 16);
        ctx.restore();
      }

      ctx.strokeStyle = c.border;
      ctx.fillStyle = c.muted;
      ctx.font = "12px monospace";
      for (let i = 0; i <= 4; i++) {
        const v = (maxVal * i) / 4;
        const y = yFor(v);
        ctx.beginPath(); ctx.moveTo(pad.left, y); ctx.lineTo(w - pad.right, y); ctx.stroke();
        ctx.textAlign = "right";
        ctx.fillText(fmtNum(v), pad.left - 8, y + 4);
      }

      if (state.showLoadShape) {
        ctx.textAlign = "left";
        ctx.fillText(maxClients + "c", w - pad.right + 6, yCli(maxClients) + 4);
        ctx.fillText("0c", w - pad.right + 6, pad.top + plotH + 4);
      }

      ctx.textAlign = "center";
      const step = Math.max(1, Math.floor(n / 8));
      for (let i = 0; i < n; i += step) {
        ctx.fillText((refRun.buckets[i].t / 1000).toFixed(1) + "s", xFor(i), h - 10);
      }

      if (state.showLoadShape) {
        ctx.save();
        ctx.strokeStyle = c.muted;
        ctx.setLineDash([5, 4]);
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        for (let i = 0; i < n; i++) {
          const x = xFor(i), y = yCli(refRun.buckets[i].c);
          if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
        }
        ctx.stroke();
        ctx.restore();
      }

      for (const run of visible) {
        const col = cmap[run.version];
        ctx.save();
        ctx.strokeStyle = col;
        ctx.lineWidth = 2.4;
        ctx.beginPath();
        for (let i = 0; i < run.buckets.length; i++) {
          const x = xFor(i), y = yFor(run.buckets[i][state.metric] || 0);
          if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
        }
        ctx.stroke();
        ctx.lineTo(xFor(run.buckets.length - 1), pad.top + plotH);
        ctx.lineTo(xFor(0), pad.top + plotH);
        ctx.closePath();
        ctx.fillStyle = col;
        ctx.globalAlpha = 0.09;
        ctx.fill();
        ctx.restore();
      }

      if (state.hoverIdx >= 0 && state.hoverIdx < n) {
        const x = xFor(state.hoverIdx);
        ctx.save();
        ctx.strokeStyle = c.fg;
        ctx.globalAlpha = 0.4;
        ctx.setLineDash([3, 3]);
        ctx.beginPath(); ctx.moveTo(x, pad.top); ctx.lineTo(x, pad.top + plotH); ctx.stroke();
        ctx.restore();

        const parts = [`t=${(refRun.buckets[state.hoverIdx].t / 1000).toFixed(2)}s (${refRun.buckets[state.hoverIdx].c}c)`];
        for (const run of visible) {
          const b = run.buckets[state.hoverIdx];
          if (!b) continue;
          ctx.fillStyle = cmap[run.version];
          ctx.beginPath(); ctx.arc(x, yFor(b[state.metric] || 0), 4.5, 0, Math.PI * 2); ctx.fill();
          const unit = state.metric === "rps" ? "/s" : state.metric === "err" ? " err" : "µs";
          parts.push(`${run.version.slice(0, 6)}: ${Math.round(b[state.metric] || 0).toLocaleString()}${unit}`);
        }
        document.getElementById("hover-readout").textContent = parts.join("  |  ");
      } else {
        document.getElementById("hover-readout").textContent = "Hover chart to inspect exact 250ms bucket values";
      }
    }

    function renderEndurance(testId, canvasId, cardsId) {
      const items = RAW.endurance.filter((e) => e.test_id === testId);
      const canvas = document.getElementById(canvasId);
      const { ctx, w, h } = setupCanvas(canvas);
      const c = colors();
      const cmap = { "01-original": c.v1, "02-std-optimized": c.v2, "03-tokio-hyper": c.v3 };

      const pad = { top: 14, right: 16, bottom: 26, left: 56 };
      const plotW = w - pad.left - pad.right;
      const plotH = h - pad.top - pad.bottom;

      let maxLen = 1, maxVal = 10;
      for (const it of items) {
        const fullBuckets = it.buckets.length > 1 ? it.buckets.slice(0, -1) : it.buckets;
        if (fullBuckets.length > maxLen) maxLen = fullBuckets.length;
        for (const b of fullBuckets) if (b.rps > maxVal) maxVal = b.rps;
      }
      maxVal *= 1.12;

      ctx.clearRect(0, 0, w, h);
      ctx.strokeStyle = c.border;
      ctx.fillStyle = c.muted;
      ctx.font = "12px monospace";
      for (let i = 0; i <= 3; i++) {
        const val = (maxVal * i) / 3;
        const y = pad.top + plotH - (val / maxVal) * plotH;
        ctx.beginPath(); ctx.moveTo(pad.left, y); ctx.lineTo(w - pad.right, y); ctx.stroke();
        ctx.textAlign = "right";
        ctx.fillText(fmtNum(val), pad.left - 8, y + 4);
      }

      ctx.textAlign = "center";
      for (let i = 0; i < maxLen; i += Math.max(1, Math.floor(maxLen / 5))) {
        const x = pad.left + (i / Math.max(1, maxLen - 1)) * plotW;
        ctx.fillText(((i + 1) * 0.25).toFixed(1) + "s", x, h - 6);
      }

      const cardsEl = document.getElementById(cardsId);
      cardsEl.innerHTML = "";
      for (const it of items) {
        const fullBuckets = it.buckets.length > 1 ? it.buckets.slice(0, -1) : it.buckets;
        ctx.save();
        ctx.strokeStyle = cmap[it.version];
        ctx.lineWidth = 2.2;
        ctx.beginPath();
        for (let i = 0; i < fullBuckets.length; i++) {
          const x = pad.left + (i / Math.max(1, maxLen - 1)) * plotW;
          const y = pad.top + plotH - (fullBuckets[i].rps / maxVal) * plotH;
          if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
        }
        ctx.stroke();
        ctx.restore();

        const box = document.createElement("div");
        box.className = "mini-box";
        const extra = it.extrapolated_1m_secs ? `~${Math.round(it.extrapolated_1m_secs)}s est for 1M` : `${it.duration_secs.toFixed(2)}s • p99 ${it.p99_us}µs • ${it.errors} err`;
        box.innerHTML = `<div class="muted"><span class="swatch" style="background:${cmap[it.version]};margin-right:6px;vertical-align:middle"></span>${it.version}</div><div class="big">${Math.round(it.sustained_rps).toLocaleString()} /s</div><div class="muted">${extra}</div>`;
        cardsEl.appendChild(box);
      }
    }

    function drawDispatchChart() {
      const canvas = document.getElementById("dispatch-canvas");
      const { ctx, w, h } = setupCanvas(canvas);
      const c = colors();
      const cmap = { "01-original": c.v1, "02-std-optimized": c.v2, "03-tokio-hyper": c.v3 };

      const routeCounts = [10, 102, 502, 1002];
      const versions = ["01-original", "02-std-optimized", "03-tokio-hyper"];
      const pad = { top: 16, right: 16, bottom: 32, left: 66 };
      const plotW = w - pad.left - pad.right;
      const plotH = h - pad.top - pad.bottom;

      ctx.clearRect(0, 0, w, h);

      const yFor = (rps) => {
        if (state.logScale) {
          const clamped = Math.max(1000, rps);
          const ratio = (Math.log10(clamped) - 3) / 4;
          return pad.top + plotH - ratio * plotH;
        }
        return pad.top + plotH - (rps / 4500000) * plotH;
      };

      ctx.strokeStyle = c.border;
      ctx.fillStyle = c.muted;
      ctx.font = "12px monospace";
      const ticks = state.logScale ? [1000, 10000, 100000, 1000000, 10000000] : [0, 1500000, 3000000, 4500000];
      for (const tick of ticks) {
        const y = yFor(tick);
        ctx.beginPath(); ctx.moveTo(pad.left, y); ctx.lineTo(w - pad.right, y); ctx.stroke();
        ctx.textAlign = "right";
        ctx.fillText(fmtNum(tick), pad.left - 8, y + 4);
      }

      const groupW = plotW / routeCounts.length;
      const barW = Math.min(34, (groupW - 24) / versions.length);
      for (let g = 0; g < routeCounts.length; g++) {
        const rc = routeCounts[g];
        const left = pad.left + g * groupW + (groupW - barW * versions.length - 8) / 2;
        ctx.fillStyle = c.muted;
        ctx.textAlign = "center";
        ctx.fillText(rc + " routes", pad.left + (g + 0.5) * groupW, h - 10);
        for (let v = 0; v < versions.length; v++) {
          const item = RAW.dispatch.find((d) => d.mode === "single-core" && d.routes === rc && d.version === versions[v]);
          if (!item) continue;
          const x = left + v * (barW + 4);
          const y = yFor(item.req_per_sec);
          ctx.fillStyle = cmap[versions[v]];
          ctx.fillRect(x, y, barW, pad.top + plotH - y);
        }
      }

      const par = RAW.dispatch.filter((d) => d.threads > 1);
      const summary = document.getElementById("dispatch-summary");
      let rows = "";
      for (const p of par) {
        rows += `<div class="row-between"><span>${p.version}</span><strong>${fmtNum(p.req_per_sec)}/s (${p.duration_secs.toFixed(2)}s)</strong></div>`;
      }
      summary.innerHTML = `
        <div class="mini-box">
          <div class="muted" style="margin-bottom:6px">All-Core Zipfian Flood (${par[0] ? fmtNum(par[0].total_requests) : ''} reqs)</div>
          ${rows}
          <div class="muted" style="margin-top:6px">01-original Services is !Sync (single-threaded only).</div>
        </div>
      `;
    }

    function renderAll() {
      renderHeaderAndKpis();
      renderTabs();
      renderTable();
      drawTrafficChart();
      renderEndurance("million_keep_alive", "endurance-1m-canvas", "endurance-1m-cards");
      renderEndurance("two_million_pipelined", "endurance-2m-canvas", "endurance-2m-cards");
      drawDispatchChart();
    }

    document.querySelectorAll(".metric-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.metric = btn.dataset.metric;
        renderTabs();
        drawTrafficChart();
      });
    });
    document.querySelectorAll(".series-toggle").forEach((cb) => {
      cb.addEventListener("change", () => {
        state.visible[cb.dataset.series] = cb.checked;
        drawTrafficChart();
      });
    });
    document.getElementById("toggle-load-shape").addEventListener("change", (e) => {
      state.showLoadShape = e.target.checked;
      drawTrafficChart();
    });
    document.getElementById("toggle-log-scale").addEventListener("click", (e) => {
      state.logScale = !state.logScale;
      e.target.textContent = "Scale: " + (state.logScale ? "Log" : "Linear");
      drawDispatchChart();
    });
    document.getElementById("theme-toggle").addEventListener("click", (e) => {
      const next = document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", next);
      e.target.textContent = next === "dark" ? "Light Mode" : "Dark Mode";
      renderAll();
    });

    const trafficCanvas = document.getElementById("traffic-canvas");
    trafficCanvas.addEventListener("mousemove", (e) => {
      const rect = trafficCanvas.getBoundingClientRect();
      const plotW = rect.width - 120;
      const relX = (e.clientX - rect.left - 66) / Math.max(1, plotW);
      const refRun = RAW.graphs.find((g) => g.graph_id === state.graphId && g.version === "03-tokio-hyper");
      const n = refRun ? refRun.buckets.length : 1;
      state.hoverIdx = relX >= 0 && relX <= 1 ? Math.round(relX * (n - 1)) : -1;
      drawTrafficChart();
    });
    trafficCanvas.addEventListener("mouseleave", () => {
      state.hoverIdx = -1;
      drawTrafficChart();
    });
    window.addEventListener("resize", renderAll);
    renderAll();
  </script>
</body>
</html>
"#;
