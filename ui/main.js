const { listen } = window.__TAURI__.event;
const { invoke } = window.__TAURI__.core;

const $ = (id) => document.getElementById(id);
const island = $("island");

// Show each line slightly early; it reads as "on time" once the fade-in finishes.
const LEAD_MS = 150;
const TITLE_MS = 2800;
const EXP = { w: 500, r: 38 };
const CORNER = 76;
const compactBounds = { min: 190, max: 440 };

let metrics = { notch: false, notch_w: 0, top_h: 0 };
let compactW = 220;
let playback = { status: "closed" };
let lyrics = null;
let listKey = null;
let idx = null;
let compactText = null;
let titleUntil = 0;
let expanded = false;
let collapseTimer;
let hitRect = null;

const clamp01 = (x) => Math.min(1, Math.max(0, x));
const fmt = (ms) => {
  const s = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};

/* ---------- shape ---------- */

const inset = () => (metrics.notch ? metrics.top_h : 0);
const expandedH = () => inset() + (metrics.notch ? 250 : 256);
const compactMid = () => inset() + (metrics.notch ? 16 : 17);

function geometry() {
  if (expanded) return { w: EXP.w, h: expandedH(), r: EXP.r };
  return { w: compactW, h: inset() + (metrics.notch ? 32 : 34), r: metrics.notch ? 18 : 17 };
}

function place(el, x, y, sx, sy = sx) {
  el.style.transform = `translate(${x}px, ${y}px) scale(${sx}, ${sy})`;
}

function applyShape() {
  const { w, h, r } = geometry();
  const H = expandedH();
  const x0 = (EXP.w - w) / 2;
  const topR = metrics.notch ? 0 : r;
  const s = (2 * r) / CORNER;

  place($("sh-h"), x0 + r, 0, (w - 2 * r) / EXP.w, h / H);
  place($("sh-v"), x0, topR, w / EXP.w, (h - topR - r) / H);
  place($("sh-tl"), x0, 0, s);
  place($("sh-tr"), x0 + w - 2 * r, 0, s);
  place($("sh-bl"), x0, h - 2 * r, s);
  place($("sh-br"), x0 + w - 2 * r, h - 2 * r, s);
  place($("shadow"), x0, 0, w / EXP.w, h / H);
  place($("ambient-clip"), x0, 0, w / EXP.w, h / H);

  const mid = compactMid();
  $("c-art-pos").style.transform = `translate(${x0 + 6}px, ${mid - 11}px)`;
  $("c-bars-pos").style.transform = `translate(${x0 + w - 31}px, ${mid - 7}px)`;

  hitRect = { x: x0, y: 0, w, h };
  sendRect();
}

function sendRect() {
  if (!hitRect) return;
  const rect = island.classList.contains("hidden")
    ? { x: 0, y: 0, w: 0, h: 0 }
    : { x: island.offsetLeft + hitRect.x, y: island.offsetTop + hitRect.y, w: hitRect.w, h: hitRect.h };
  invoke("set_hit_rect", { rect });
}

function applyMetrics(m) {
  if (!m) return;
  metrics = m;
  island.classList.toggle("notch", m.notch);
  const root = document.documentElement.style;
  root.setProperty("--top", `${m.top_h}px`);
  root.setProperty("--exp-h", `${expandedH()}px`);
  root.setProperty("--cmid", `${compactMid()}px`);
  if (m.notch) compactBounds.min = Math.max(compactBounds.min, m.notch_w + 80);
  resizeCompact(true);
}

/* ---------- playback & lyrics ---------- */

function position() {
  if (playback.status !== "active") return 0;
  const elapsed = playback.playing ? Date.now() - playback.at_ms : 0;
  return Math.min(playback.position_ms + elapsed, playback.track.duration_ms);
}

function lineIndex(lines, pos) {
  let lo = 0, hi = lines.length - 1, found = -1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (lines[mid].t <= pos) { found = mid; lo = mid + 1; } else hi = mid - 1;
  }
  return found;
}

const ready = () => lyrics && lyrics.track_id === playback.track?.id;
const syncedLines = () => (ready() && lyrics.kind === "synced" ? lyrics.lines : null);

function message() {
  if (!ready()) return "Looking for lyrics…";
  return {
    instrumental: "♪ Instrumental",
    plain: "Lyrics aren't synced",
    missing: "No lyrics found",
  }[lyrics.kind] ?? "";
}

function renderList() {
  const list = $("list");
  const lines = syncedLines();
  list.replaceChildren(
    ...(lines ? lines.map((l) => l.text || "♪") : [message()]).map((t) => {
      const d = document.createElement("div");
      d.textContent = t;
      if (!lines) d.className = "message";
      return d;
    }),
  );
  idx = null;
  if (!lines) center(0, false);
}

function center(i, highlight = true) {
  const list = $("list");
  list.querySelector(".active")?.classList.remove("active");
  const row = list.children[Math.max(i, 0)];
  if (!row) return;
  if (highlight && i >= 0) row.classList.add("active");
  const vp = list.parentElement.clientHeight;
  list.style.transform = `translateY(${vp / 2 - (row.offsetTop + row.offsetHeight / 2)}px)`;
}

function swap(el, cls = "swap") {
  el.classList.remove(cls);
  void el.offsetWidth;
  el.classList.add(cls);
}

const measure = document.createElement("canvas").getContext("2d");
function resizeCompact(force = false) {
  const el = $("c-text");
  measure.font = getComputedStyle(el).font;
  const text = Math.ceil(measure.measureText(el.textContent).width);
  const w = Math.min(compactBounds.max, Math.max(compactBounds.min, text + 94));
  el.style.maxWidth = `${w - 94}px`;
  if (w !== compactW || force) {
    compactW = w;
    if (!expanded || force) applyShape();
  }
}

function setCompact(text, isTitle) {
  if (text === compactText) return;
  compactText = text;
  const el = $("c-text");
  el.textContent = text;
  el.classList.toggle("title", isTitle);
  swap(el);
  resizeCompact();
}

function frame() {
  requestAnimationFrame(frame);
  if (playback.status !== "active") return;

  const t = playback.track;
  const key = `${t.id}|${lyrics?.track_id}|${lyrics?.kind}`;
  if (key !== listKey) {
    listKey = key;
    renderList();
  }

  const pos = position();
  const at = pos + LEAD_MS;
  const lines = syncedLines();
  let text = null;
  let p = 1;

  if (lines) {
    const i = lineIndex(lines, at);
    if (i !== idx) {
      idx = i;
      center(i);
    }
    if (i >= 0) {
      text = lines[i].text || "♪";
      const start = lines[i].t;
      const next = lines[i + 1]?.t ?? start + 5000;
      // Sweep across 90% of the gap so it finishes before the singer pauses.
      p = clamp01((at - start) / (Math.min(next - start, 6000) * 0.9));
    }
  }

  const showTitle = !text || Date.now() < titleUntil;
  setCompact(showTitle ? `${t.name} — ${t.artist}` : text, showTitle);
  $("c-text").style.setProperty("--p", playback.playing ? p : 1);

  if (expanded) {
    const d = t.duration_ms || 1;
    $("fill").style.transform = `scaleX(${pos / d})`;
    $("elapsed").textContent = fmt(pos);
    $("remain").textContent = `-${fmt(d - pos)}`;
  }
}

async function onTrack(track) {
  titleUntil = Date.now() + TITLE_MS;
  $("title").textContent = track.name;
  $("artist").textContent = track.artist;
  $("art").src = track.artwork || "";
  $("c-art").src = track.artwork || "";
  $("ambient").style.backgroundImage = track.artwork ? `url("${track.artwork}")` : "";
  swap($("c-art"), "pop");

  if (!ready()) {
    const l = await invoke("get_lyrics");
    if (l?.track_id === track.id) lyrics = l;
  }
}

function pickAccent() {
  try {
    const c = document.createElement("canvas");
    c.width = c.height = 12;
    const g = c.getContext("2d");
    g.drawImage($("art"), 0, 0, 12, 12);
    const d = g.getImageData(0, 0, 12, 12).data;
    let best = null, bestScore = -1;
    for (let i = 0; i < d.length; i += 4) {
      const max = Math.max(d[i], d[i + 1], d[i + 2]);
      const min = Math.min(d[i], d[i + 1], d[i + 2]);
      const score = (max - min) * (max / 255);
      if (score > bestScore) { bestScore = score; best = [d[i], d[i + 1], d[i + 2]]; }
    }
    // Lift dark picks so the equalizer stays visible on black.
    const lift = Math.max(1, 170 / Math.max(...best));
    const rgb = best.map((v) => Math.min(255, Math.round(v * lift)));
    if (bestScore > 30) island.style.setProperty("--accent", rgb.join(", "));
    else island.style.removeProperty("--accent");
  } catch {
    island.style.removeProperty("--accent");
  }
}

function setExpanded(v) {
  const next = v && playback.status === "active";
  if (next === expanded) return;
  expanded = next;
  island.classList.toggle("expanded", expanded);
  applyShape();
  if (expanded && idx !== null) center(idx);
}

(async () => {
  await listen("metrics", ({ payload }) => applyMetrics(payload));

  await listen("lyrics", ({ payload }) => {
    lyrics = payload;
  });

  await listen("playback", ({ payload }) => {
    const prevId = playback.track?.id;
    playback = payload;
    const active = payload.status === "active";
    island.classList.toggle("hidden", !active);
    if (!active) {
      setExpanded(false);
      sendRect();
      return;
    }
    island.classList.toggle("paused", !payload.playing);
    if (payload.track.id !== prevId) onTrack(payload.track);
    sendRect();
  });

  await listen("hover", ({ payload }) => {
    clearTimeout(collapseTimer);
    if (payload) setExpanded(true);
    else collapseTimer = setTimeout(() => setExpanded(false), 220);
  });

  applyMetrics(await invoke("metrics"));
})();

$("art").addEventListener("load", pickAccent);

document.querySelectorAll("[data-action]").forEach((b) =>
  b.addEventListener("click", () => {
    if (b.dataset.action === "playpause" && playback.status === "active") {
      playback.position_ms = position();
      playback.at_ms = Date.now();
      playback.playing = !playback.playing;
      island.classList.toggle("paused", !playback.playing);
    }
    invoke("control", { action: b.dataset.action });
  }),
);

applyShape();
requestAnimationFrame(frame);
