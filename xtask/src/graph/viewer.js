(function () {
'use strict';
/* The viewer of one graph page. It draws on a canvas, not in the DOM: a graph
   has thousands of lines and circles, and a DOM node for each made every pan
   and every hover slow. Static shapes are built once as Path2D objects. A frame
   is a few dozen draw calls. */
var errBox = document.getElementById('err');
function fail(e) { errBox.style.display = 'block'; errBox.textContent = 'Page error: ' + (e && e.stack || e); }
window.addEventListener('error', function (ev) { fail(ev.error || ev.message); });
try { main(); } catch (e) { fail(e); }

function main() {
const D = JSON.parse(document.getElementById('graph-data').textContent);
const KEY = D.key, G = D, nodes = D.nodes, N = nodes.length;
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const ONE = { modules: 'module', types: 'type', functions: 'function' }[KEY];
const MANY = { modules: 'modules', types: 'types', functions: 'functions' }[KEY];
const KIND_HELP = {
  use: 'uses a name that the other module defines', call: 'calls or names the function',
  field: 'has a field of this type', alias: 'is a type alias for this type',
  bound: 'names the type in a bound, a where clause or a supertrait',
  param: 'a method takes this type', return: 'a method returns this type', impl: 'implements this trait'
};
const WEAK = new Set(['param', 'return', 'bound']);

document.querySelectorAll('.tabs a').forEach(a => { if (a.getAttribute('href') === KEY + '.html') a.setAttribute('aria-current', 'page'); });

/* ---- graph structure ---- */
const out = Array.from({ length: N }, () => []), inn = Array.from({ length: N }, () => []);
G.edges.forEach((e, k) => {
  out[e[0]].push({ n: e[1], w: e[2], k: e[3], e: k });
  inn[e[1]].push({ n: e[0], w: e[2], k: e[3], e: k });
});
const ranks = (() => {
  const rank = key => {
    const order = nodes.map((_, i) => i).sort((a, b) => nodes[b][key] - nodes[a][key] || a - b);
    const r = new Array(N); order.forEach((i, p) => { r[i] = p + 1; });
    return { order, r };
  };
  return { b: rank('b'), fi: rank('fi'), cl: rank('cl') };
})();
const quart = fn => { const a = nodes.map(fn).sort((x, y) => x - y); return a[Math.min(N - 1, Math.floor(N * 0.75))] || 0; };
const HI_IN = Math.max(3, quart(n => n.fi)), HI_OUT = Math.max(3, quart(n => n.fo));
const maxColor = Math.max(0, ...nodes.map(n => n.c)) + 1;

/* ---- theme ---- */
const mq = matchMedia('(prefers-color-scheme: light)');
let T = {}, COLORS = [];
function readTheme() {
  const cs = getComputedStyle(document.documentElement), v = n => cs.getPropertyValue(n).trim();
  T = { bg: v('--bg'), ink: v('--ink'), mute: v('--mute'), hot: v('--hot'), cool: v('--cool') };
  COLORS = [];
  for (let i = 0; i < maxColor; i++) {
    const hue = (20 + 47 * i) % 360, light = mq.matches;
    COLORS.push(`hsl(${hue} ${light ? 70 : 68}% ${light ? (i % 2 ? 38 : 44) : (i % 2 ? 72 : 66)}%)`);
  }
  document.querySelectorAll('.chip').forEach(c => c.style.setProperty('--c', COLORS[+c.dataset.c]));
}

/* ---- static geometry, built once ---- */
const edgeGeo = new Float32Array(G.edges.length * 6);
const buckets = [];            // { path, color, w, a, dash }
const arrowPaths = new Array(maxColor).fill(null).map(() => new Path2D());
const nodePaths = new Array(maxColor).fill(null).map(() => new Path2D());
(function build() {
  const map = new Map();
  G.edges.forEach((e, k) => {
    const [f, t, w, kinds] = e, a = nodes[f], b = nodes[t];
    const dx = b.x - a.x, dy = b.y - a.y, len = Math.max(Math.hypot(dx, dy), 1e-6);
    const ux = dx / len, uy = dy / len;
    const sx = a.x + ux * (a.r + 1), sy = a.y + uy * (a.r + 1);
    const ex = b.x - ux * (b.r + 2), ey = b.y - uy * (b.r + 2);
    const bend = Math.min(Math.max(len * 0.14, 2), 70);
    const cx = (a.x + b.x) / 2 + uy * bend, cy = (a.y + b.y) / 2 - ux * bend;
    edgeGeo.set([sx, sy, cx, cy, ex, ey], k * 6);
    const lw = Math.log(1 + w);
    const width = Math.round(Math.min(0.5 + 0.42 * lw, 3.2) * 4) / 4;
    const alpha = Math.round(Math.min(0.13 + 0.075 * lw, 0.62) * 20) / 20;
    const dash = Object.keys(kinds).every(x => WEAK.has(x));
    const id = a.c + '|' + width + '|' + alpha + '|' + dash;
    let bk = map.get(id);
    if (!bk) { bk = { path: new Path2D(), color: a.c, w: width, a: alpha, dash }; map.set(id, bk); buckets.push(bk); }
    bk.path.moveTo(sx, sy); bk.path.quadraticCurveTo(cx, cy, ex, ey);
    addArrow(arrowPaths[a.c], cx, cy, ex, ey);
  });
  buckets.sort((p, q) => p.w - q.w);
  nodes.forEach(n => { nodePaths[n.c].moveTo(n.x + n.r, n.y); nodePaths[n.c].arc(n.x, n.y, n.r, 0, 6.2832); });
})();
function addArrow(path, cx, cy, ex, ey) {
  const dx = ex - cx, dy = ey - cy, l = Math.max(Math.hypot(dx, dy), 1e-6), ux = dx / l, uy = dy / l;
  const bx = ex - ux * 6.2, by = ey - uy * 6.2;
  path.moveTo(ex, ey); path.lineTo(bx - uy * 2.9, by + ux * 2.9); path.lineTo(bx + uy * 2.9, by - ux * 2.9); path.closePath();
}
/* Spatial grid for hit tests. */
const CELL = 48, grid = new Map();
nodes.forEach((n, i) => {
  const key = Math.floor(n.x / CELL) + ',' + Math.floor(n.y / CELL);
  (grid.get(key) || grid.set(key, []).get(key)).push(i);
});
function nodeAt(wx, wy, slack) {
  const gx = Math.floor(wx / CELL), gy = Math.floor(wy / CELL);
  let best = null, bestD = Infinity;
  for (let x = gx - 1; x <= gx + 1; x++) for (let y = gy - 1; y <= gy + 1; y++) {
    const cell = grid.get(x + ',' + y); if (!cell) continue;
    for (const i of cell) {
      const n = nodes[i], d = Math.hypot(n.x - wx, n.y - wy) - n.r;
      if (d <= slack && d < bestD) { best = i; bestD = d; }
    }
  }
  return best;
}

/* ---- view state ---- */
const cv = $('cv'), ctx = cv.getContext('2d'), stage = $('stage');
let W = 1, H = 1, DPR = 1;
let view = { tx: 0, ty: 0, k: 1 }, fitK = 1;
let state = { t: 'home', mode: 'dependents' };       // the selection
let depth = null, marked = null, hl = null;          // derived from the selection
let hover = null, hoverSet = null, hoverPaths = null;
let hideEdges = false, raf = 0;

function invalidate() { if (!raf) raf = requestAnimationFrame(draw); }
function resize() {
  const r = stage.getBoundingClientRect();
  DPR = window.devicePixelRatio || 1;
  W = Math.max(1, r.width); H = Math.max(1, r.height);
  cv.width = Math.round(W * DPR); cv.height = Math.round(H * DPR);
  invalidate();
}
function computeFit() {
  const m = 36, kx = (W - 2 * m) / G.size[0], ky = (H - 2 * m - 24) / G.size[1];
  fitK = Math.max(Math.min(kx, ky), 0.02);
  return { k: fitK, tx: (W - G.size[0] * fitK) / 2, ty: (H - G.size[1] * fitK) / 2 + 12 };
}
function fit(animate) {
  const f = computeFit();
  if (animate) animateTo(f); else { view = f; invalidate(); }
}
let anim = 0;
function animateTo(target) {
  cancelAnimationFrame(anim);
  const from = { ...view }, t0 = performance.now(), dur = 260;
  const ease = t => 1 - Math.pow(1 - t, 3);
  (function step(now) {
    const t = Math.min(1, (now - t0) / dur), e = ease(t);
    view = { k: from.k + (target.k - from.k) * e, tx: from.tx + (target.tx - from.tx) * e, ty: from.ty + (target.ty - from.ty) * e };
    draw();
    if (t < 1) anim = requestAnimationFrame(step);
  })(t0);
}
function zoomAt(f, px, py) {
  cancelAnimationFrame(anim);
  const k = Math.min(Math.max(view.k * f, fitK * 0.5), Math.max(fitK * 40, 3));
  const r = k / view.k;
  view = { k, tx: px - (px - view.tx) * r, ty: py - (py - view.ty) * r };
  invalidate();
}
function focusNode(i) {
  const n = nodes[i], sx = n.x * view.k + view.tx, sy = n.y * view.k + view.ty;
  const inside = sx > W * 0.1 && sx < W * 0.9 && sy > H * 0.1 && sy < H * 0.9;
  const k = Math.max(view.k, fitK * 1.8);
  if (inside && k === view.k) return;
  animateTo({ k, tx: W / 2 - n.x * k, ty: H / 2 - n.y * k });
}

/* ---- drawing ---- */
function draw() {
  raf = 0;
  const k = view.k, dim = depth ? 0.05 : marked ? 0.08 : hoverSet ? 0.07 : 1;
  ctx.setTransform(DPR, 0, 0, DPR, 0, 0);
  ctx.fillStyle = T.bg; ctx.fillRect(0, 0, W, H);
  ctx.setTransform(DPR * k, 0, 0, DPR * k, DPR * view.tx, DPR * view.ty);
  ctx.lineCap = 'round';
  drawBubbles(k);
  drawEdges(k, dim);
  drawNodes();
  drawHighlight(k);
  ctx.setTransform(DPR, 0, 0, DPR, 0, 0);
  drawLabels(k);
}
function drawBubbles(k) {
  const a = marked ? 0.35 : (depth || hoverSet) ? 0.5 : 1;
  G.groups.forEach(g => {
    if (!g.b) return;
    ctx.beginPath(); ctx.arc(g.b[0], g.b[1], g.b[2], 0, 6.2832);
    ctx.globalAlpha = 0.055 * a * (marked && !marked.groups.has(g) ? 0.5 : 1); ctx.fillStyle = COLORS[g.c]; ctx.fill();
    ctx.globalAlpha = 0.3 * a; ctx.strokeStyle = COLORS[g.c]; ctx.lineWidth = Math.max(1, 1 / k); ctx.stroke();
  });
  ctx.globalAlpha = 1;
}
function drawEdges(k, dim) {
  if (hideEdges) return;
  for (const b of buckets) {
    ctx.globalAlpha = b.a * dim; ctx.strokeStyle = COLORS[b.color];
    ctx.lineWidth = Math.max(b.w, 0.7 / k);
    ctx.setLineDash(b.dash ? [5, 4] : []);
    ctx.stroke(b.path);
  }
  ctx.setLineDash([]);
  ctx.globalAlpha = 0.8 * dim;
  for (let c = 0; c < maxColor; c++) { ctx.fillStyle = COLORS[c]; ctx.fill(arrowPaths[c]); }
  ctx.globalAlpha = 1;
}
function drawNodes() {
  const a = depth ? 0.1 : marked ? 0.12 : hoverSet ? 0.2 : 1;
  ctx.globalAlpha = a; ctx.lineWidth = 1.5; ctx.strokeStyle = T.bg;
  for (let c = 0; c < maxColor; c++) { ctx.fillStyle = COLORS[c]; ctx.fill(nodePaths[c]); ctx.stroke(nodePaths[c]); }
  ctx.globalAlpha = 1;
}
function drawCircle(n, color, ring, ringW, alpha) {
  ctx.globalAlpha = alpha;
  ctx.beginPath(); ctx.arc(n.x, n.y, n.r, 0, 6.2832);
  ctx.fillStyle = color; ctx.fill();
  ctx.lineWidth = ringW; ctx.strokeStyle = ring; ctx.stroke();
}
function drawHighlight(k) {
  const ring = state.mode === 'dependents' ? T.hot : T.cool;
  if (depth && hl) {
    ctx.strokeStyle = ring; ctx.fillStyle = ring; ctx.globalAlpha = 0.85;
    ctx.lineWidth = Math.max(1.6, 1.2 / k);
    ctx.stroke(hl.edges); ctx.fill(hl.arrows);
    for (const i of hl.nodes) {
      const d = depth[i], n = nodes[i];
      drawCircle(n, COLORS[n.c], d === 0 ? T.ink : ring, Math.max(d === 0 ? 3.6 : 2.8, 1.8 / k), d === 0 ? 1 : Math.max(0.45, 1 - 0.15 * (d - 1)));
    }
  } else if (marked) {
    for (const i of marked.nodes) { const n = nodes[i]; drawCircle(n, COLORS[n.c], T.bg, 1.5, 1); }
  } else if (hoverSet && hoverPaths) {
    ctx.strokeStyle = T.ink; ctx.fillStyle = T.ink; ctx.globalAlpha = 0.75; ctx.lineWidth = Math.max(1.2, 1 / k);
    ctx.stroke(hoverPaths.edges); ctx.fill(hoverPaths.arrows);
    for (const i of hoverSet) { const n = nodes[i]; drawCircle(n, COLORS[n.c], i === hover ? T.ink : T.bg, i === hover ? 2.6 : 1.5, 1); }
  }
  ctx.globalAlpha = 1;
}
function labelled(i) {
  const n = nodes[i];
  if (depth) return depth[i] === 0 || depth[i] === 1;
  if (marked) return marked.set.has(i);
  if (hoverSet) return hoverSet.has(i);
  return n.lab === 1 || view.k > fitK * 2.4;
}
function drawLabels(k) {
  const fs = G.font * k;
  ctx.textAlign = 'center'; ctx.lineJoin = 'round';
  // Group names.
  const gfs = (G.font + 1.5) * k;
  if (gfs >= 6) {
    ctx.font = `650 ${gfs}px ui-sans-serif, -apple-system, Arial, sans-serif`;
    G.groups.forEach(g => {
      if (!g.b) return;
      const x = g.b[0] * k + view.tx, y = (g.b[1] - g.b[2] - 6) * k + view.ty;
      if (x < -80 || x > W + 80 || y < -20 || y > H + 20) return;
      ctx.globalAlpha = marked || depth ? 0.45 : 0.95; ctx.fillStyle = COLORS[g.c];
      ctx.fillText(g.l.toUpperCase(), x, y);
    });
  }
  if (state.t === 'n') drawSelectedLabel();
  if (fs < 5) { ctx.globalAlpha = 1; return; }
  ctx.font = `500 ${fs}px ui-sans-serif, -apple-system, Arial, sans-serif`;
  ctx.lineWidth = 3; ctx.strokeStyle = T.bg; ctx.globalAlpha = 1;
  for (let i = 0; i < N; i++) {
    if (!labelled(i) || (state.t === 'n' && i === state.i)) continue;
    const n = nodes[i], x = n.x * k + view.tx, y = (n.y + n.r) * k + view.ty + fs + 2;
    if (x < -60 || x > W + 60 || y < -10 || y > H + 30) continue;
    ctx.fillStyle = T.ink; ctx.strokeText(n.l, x, y); ctx.fillText(n.l, x, y);
    if (G.showSub && fs > 6) {
      ctx.font = `400 ${fs - 2 * k}px ui-sans-serif, -apple-system, Arial, sans-serif`;
      ctx.fillStyle = T.mute; ctx.strokeText(n.s, x, y + fs); ctx.fillText(n.s, x, y + fs);
      ctx.font = `500 ${fs}px ui-sans-serif, -apple-system, Arial, sans-serif`;
    }
  }
}

/* The selected node always has a readable name, at any zoom level. */
function drawSelectedLabel() {
  const n = nodes[state.i], x = n.x * view.k + view.tx, y = (n.y + n.r) * view.k + view.ty + 16;
  ctx.font = '650 13px ui-sans-serif, -apple-system, Arial, sans-serif';
  ctx.lineWidth = 4; ctx.strokeStyle = T.bg; ctx.fillStyle = T.ink; ctx.globalAlpha = 1;
  ctx.strokeText(n.l, x, y); ctx.fillText(n.l, x, y);
}

/* ---- derived selection state ---- */
function reach(i, dir) {
  const adj = dir === 'dependents' ? inn : out;
  const d = new Int32Array(N).fill(-1); d[i] = 0;
  const q = [i];
  for (let h = 0; h < q.length; h++) for (const x of adj[q[h]]) if (d[x.n] < 0) { d[x.n] = d[q[h]] + 1; q.push(x.n); }
  return { depth: d, order: q };
}
function edgePaths(list) {
  const edges = new Path2D(), arrows = new Path2D();
  for (const k of list) {
    const g = edgeGeo.subarray(k * 6, k * 6 + 6);
    edges.moveTo(g[0], g[1]); edges.quadraticCurveTo(g[2], g[3], g[4], g[5]); addArrow(arrows, g[2], g[3], g[4], g[5]);
  }
  return { edges, arrows };
}
function deriveSelection() {
  depth = null; marked = null; hl = null;
  if (state.t === 'n') {
    const r = reach(state.i, state.mode); depth = r.depth;
    const dep = state.mode === 'dependents', list = [];
    G.edges.forEach((e, k) => {
      const f = e[0], t = e[1];
      if (dep ? (depth[t] >= 0 && depth[f] === depth[t] + 1) : (depth[f] >= 0 && depth[t] === depth[f] + 1)) list.push(k);
    });
    hl = Object.assign(edgePaths(list), { nodes: r.order });
  } else if (state.t === 'g' || state.t === 'c') {
    const set = new Set(), gs = new Set();
    nodes.forEach((n, i) => { if (state.t === 'g' ? n.g === state.i : n.c === state.i) { set.add(i); } });
    G.groups.forEach((g, gi) => { if (state.t === 'g' ? gi === state.i : g.c === state.i) gs.add(g); });
    marked = { set, nodes: [...set], groups: gs };
  }
  setHover(null);
  invalidate();
}
function setHover(i) {
  if (i === hover) return;
  hover = i; hoverSet = null; hoverPaths = null;
  if (i !== null && !depth && !marked) {
    hoverSet = new Set([i]); const list = [];
    for (const x of out[i]) { hoverSet.add(x.n); list.push(x.e); }
    for (const x of inn[i]) { hoverSet.add(x.n); list.push(x.e); }
    hoverPaths = edgePaths(list);
  }
  invalidate();
}

/* ---- history: every selection is one entry, so Back and Forward work ---- */
const entries = [{ t: 'home', mode: 'dependents' }];
let pos = 0, maxPos = 0, internal = false;
function hashOf(s) {
  if (s.t === 'home') return location.pathname + location.search;
  return '#' + s.t + s.i + (s.t === 'n' && s.mode === 'dependencies' ? '~d' : '');
}
function parseHash() {
  const m = location.hash.match(/^#([ngc])(\d+)(~d)?$/);
  if (!m) return { t: 'home', mode: 'dependents' };
  const i = +m[2], lim = m[1] === 'n' ? N : m[1] === 'g' ? G.groups.length : maxColor;
  if (i >= lim) return { t: 'home', mode: 'dependents' };
  return { t: m[1], i, mode: m[3] ? 'dependencies' : 'dependents' };
}
function same(a, b) { return a.t === b.t && a.i === b.i && a.mode === b.mode; }
function go(entry, opt) {
  entry.mode = entry.mode || state.mode;
  if (!(opt && opt.replace) && same(entry, entries[pos])) return;
  if (opt && opt.replace) { entries[pos] = entry; try { history.replaceState({ pos }, '', hashOf(entry)); } catch (e) { internal = true; } }
  else {
    entries.length = pos + 1; entries.push(entry); pos++; maxPos = pos;
    try { history.pushState({ pos }, '', hashOf(entry)); } catch (e) { internal = true; }
  }
  apply(entry, !(opt && opt.keepView));
}
function step(d) {
  const target = pos + d;
  if (target < 0 || target > maxPos) return;
  if (internal) { pos = target; apply(entries[pos], true); }
  else history.go(d);
}
window.addEventListener('popstate', ev => {
  const s = ev.state;
  if (s && typeof s.pos === 'number') {
    pos = s.pos; maxPos = Math.max(maxPos, pos);
    apply(entries[pos] || parseHash(), true);
  } else apply(parseHash(), true);
});
function apply(entry, moveView) {
  state = { ...entry };
  syncMode();
  deriveSelection();
  render(entry);
  if (moveView && entry.t === 'n') focusNode(entry.i);
  updateChips(); updateNav();
}
function updateNav() {
  $('back').disabled = pos <= 0; $('fwd').disabled = pos >= maxPos;
  let crumb = '';
  if (state.t === 'n') crumb = nodes[state.i].l;
  else if (state.t === 'g') crumb = 'Group: ' + G.groups[state.i].l;
  else if (state.t === 'c') crumb = 'Module: ' + G.tops[state.i];
  $('crumb').textContent = crumb;
}
function syncMode() {
  document.querySelectorAll('#modes [data-mode]').forEach(b => b.setAttribute('aria-pressed', b.dataset.mode === state.mode ? 'true' : 'false'));
  $('modes').className = 'seg ' + (state.mode === 'dependents' ? '' : 'cool');
}
function clearSel() { go({ t: 'home', mode: state.mode }); }
const sel = {
  node: i => go({ t: 'n', i, mode: state.mode }),
  group: i => go({ t: 'g', i, mode: state.mode }),
  color: c => (state.t === 'c' && state.i === c) ? clearSel() : go({ t: 'c', i: c, mode: state.mode })
};

/* ---- side panel ---- */
const pane = $('pane');
function itemHtml(i, extra) {
  const n = nodes[i], sub = n.s || G.groups[n.g].l;
  const kinds = extra && extra.k ? ' · <span class="k">' + esc(Object.entries(extra.k).map(([k, c]) => k + (c > 1 ? '×' + c : '')).join(', ')) + '</span>' : '';
  return `<li><button class="item" data-n="${i}"><span class="nm">${esc(n.l)}</span><span class="sb">${esc(sub)}${kinds}</span>${extra && extra.w ? '<span class="w">×' + extra.w + '</span>' : ''}</button></li>`;
}
function listHtml(entriesList, limit) {
  if (!entriesList.length) return '<p class="empty">None.</p>';
  const rows = entriesList.map((e, idx) => idx >= limit ? itemHtml(e.n, e).replace('<li>', '<li hidden>') : itemHtml(e.n, e)).join('');
  return `<ul class="list">${rows}</ul>` + (entriesList.length > limit ? `<button class="btn more" data-more>Show all ${entriesList.length}</button>` : '');
}
function wire(root) {
  root.querySelectorAll('[data-n]').forEach(b => b.addEventListener('click', () => sel.node(+b.dataset.n)));
  root.querySelectorAll('[data-g]').forEach(b => b.addEventListener('click', () => sel.group(+b.dataset.g)));
  root.querySelectorAll('[data-more]').forEach(b => b.addEventListener('click', () => {
    b.previousElementSibling.querySelectorAll('li[hidden]').forEach(li => { li.hidden = false; }); b.remove();
  }));
}
function render(entry) {
  if (entry.t === 'n') showNode(entry.i);
  else if (entry.t === 'g') showSet(G.groups[entry.i].l, 'A group of ' + MANY);
  else if (entry.t === 'c') showSet(G.tops[entry.i], 'Top-level module');
  else showHome();
  pane.scrollTop = 0;
}
function showHome() {
  const rk = (key, label, fmt) => `<h4>${label}</h4><table>` + ranks[key].order.slice(0, 8).map(i => {
    const n = nodes[i];
    return `<tr><td><button class="item" data-n="${i}"><span class="nm">${esc(n.l)}</span> <span class="sb">${esc(n.s || G.groups[n.g].l)}</span></button></td><td class="n">${fmt(n)}</td></tr>`;
  }).join('') + '</table>';
  const isolated = nodes.filter(n => n.fi === 0 && n.fo === 0).length;
  pane.innerHTML = `
    <h3>${esc(G.title)}</h3>
    <p class="read">${esc(G.subtitle)}</p>
    <p class="empty" style="margin-top:0">Built from ${esc(G.commit)}.</p>
    <p class="read" style="color:var(--mute)">${N.toLocaleString()} ${MANY} · ${G.edges.length.toLocaleString()} edges${isolated ? ' · ' + isolated + ' without edges' : ''}. Click a circle, a group name or a color chip. Or start with one of these.</p>
    <div class="legend-key"><span class="sel">the selected node</span><span>depends on it, directly or through a chain (orange)</span><span class="dep">it depends on them (teal, mode “Depends on”)</span></div>
    <div class="rank">${rk('b', 'Widest blast radius', n => n.b)}${rk('fi', 'Most direct users (fan-in)', n => n.fi)}${rk('cl', 'Most central (closeness)', n => n.cl.toFixed(2))}</div>`;
  wire(pane);
}
function role(n) {
  const hi = n.fi >= HI_IN, ho = n.fo >= HI_OUT;
  if (hi && ho) return ['Hub', `fan-in ${n.fi} and fan-out ${n.fo} are both in the top quarter. Changes spread in both directions.`];
  if (hi) return ['Foundation', `fan-in ${n.fi} is in the top quarter, and fan-out ${n.fo} is not. Many nodes lean on it, and it leans on few.`];
  if (ho) return ['Orchestrator', `fan-out ${n.fo} is in the top quarter, and fan-in ${n.fi} is not. It uses many nodes and few use it.`];
  if (n.fi === 0) return ['Leaf consumer', 'Nothing in this map uses it. It may be an entry point, or it may be reached through a trait, a macro or a test.'];
  return ['Ordinary', 'Neither its fan-in nor its fan-out is in the top quarter.'];
}
function showNode(i) {
  const n = nodes[i];
  const dep = reach(i, 'dependents'), use = reach(i, 'dependencies');
  const nDep = dep.order.length - 1, nUse = use.order.length - 1;
  const [rl, why] = role(n);
  const pct = x => N > 1 ? Math.round(100 * x / (N - 1)) : 0;
  const byDepth = r => { const c = []; r.order.slice(1).forEach(v => { c[r.depth[v]] = (c[r.depth[v]] || 0) + 1; }); return c; };
  const bars = (c, cls) => {
    const max = Math.max(...c.filter(Boolean), 1);
    return `<div class="bars ${cls}">` + c.map((v, d) => v ? `<span>depth ${d}</span><span class="bar" style="width:${Math.max(2, 100 * v / max)}%"></span><span>${v}</span>` : '').join('') + '</div>';
  };
  const cmp = (a, b) => b.w - a.w || nodes[a.n].l.localeCompare(nodes[b.n].l);
  const ins = inn[i].slice().sort(cmp), outs = out[i].slice().sort(cmp);
  const read = [];
  read.push(n.fi === 0
    ? `<p>Nothing in this map uses it directly, so a change here reaches no other ${ONE}.</p>`
    : `<p><b>${n.fi}</b> ${n.fi === 1 ? ONE + ' uses' : MANY + ' use'} it directly. A change can reach <b>${nDep}</b> of the other ${N - 1} (${pct(nDep)}%) through chains of uses.</p>`);
  read.push(n.fo === 0
    ? '<p>It uses nothing else in this map, so no change in the map can break it.</p>'
    : `<p>It uses <b>${n.fo}</b> directly and relies on <b>${nUse}</b> (${pct(nUse)}%) through chains. A change in any of them can reach it.</p>`);
  const kinds = Object.keys(KIND_HELP).filter(k => ins.concat(outs).some(e => e.k[k]));
  pane.innerHTML = `
    <h3>${esc(n.l)}</h3>
    <div class="where">${esc(n.d)}</div>
    <div class="badges"><span class="badge role" title="${esc(why)}">${rl}</span><button class="badge grp" data-g="${n.g}" title="Show this group">${esc(G.groups[n.g].l)}</button></div>
    <div class="tiles">
      <div class="tile"><b>${n.fi}</b><span>Fan-in</span><small>direct users · rank #${ranks.fi.r[i]}</small></div>
      <div class="tile"><b>${n.fo}</b><span>Fan-out</span><small>direct dependencies</small></div>
      <div class="tile hot"><b>${n.b}</b><span>Blast radius</span><small>${pct(n.b)}% of the map · rank #${ranks.b.r[i]}</small></div>
      <div class="tile"><b>${n.cl.toFixed(2)}</b><span>Closeness</span><small>rank #${ranks.cl.r[i]} of ${N}</small></div>
    </div>
    <div class="read">${read.join('')}<p style="color:var(--mute)">${esc(why)}</p></div>
    <h4>Blast radius by depth <span style="text-transform:none;letter-spacing:0">(orange)</span></h4>
    ${nDep ? bars(byDepth(dep), '') : '<p class="empty">No dependents.</p>'}
    <h4>Relies on, by depth <span style="text-transform:none;letter-spacing:0">(teal)</span></h4>
    ${nUse ? bars(byDepth(use), 'cool') : '<p class="empty">No dependencies.</p>'}
    <h4>Used directly by (${ins.length})</h4>${listHtml(ins, 15)}
    <h4>Uses directly (${outs.length})</h4>${listHtml(outs, 15)}
    ${kinds.length ? '<p class="empty" style="margin-top:14px">' + kinds.map(k => `<code>${k}</code> ${KIND_HELP[k]}`).join('<br>') + '</p>' : ''}`;
  wire(pane);
}
function showSet(title, sub) {
  const set = marked.set;
  const members = [...set].sort((a, b) => nodes[b].fi - nodes[a].fi || a - b);
  let internal = 0;
  const links = dir => {
    const m = new Map();
    for (const i of set) for (const x of (dir === 'out' ? out[i] : inn[i])) {
      if (set.has(x.n)) continue;
      const gj = nodes[x.n].g; m.set(gj, (m.get(gj) || 0) + x.w);
    }
    return [...m.entries()].sort((a, b) => b[1] - a[1]);
  };
  for (const i of set) for (const x of out[i]) if (set.has(x.n)) internal += x.w;
  const outs = links('out'), ins = links('in'), sum = a => a.reduce((s, x) => s + x[1], 0);
  const groupList = arr => arr.length ? '<ul class="list">' + arr.slice(0, 10).map(([gj, w]) => `<li><button class="item" data-g="${gj}"><span class="nm">${esc(G.groups[gj].l)}</span><span class="sb"></span><span class="w">×${w}</span></button></li>`).join('') + '</ul>' : '<p class="empty">None.</p>';
  pane.innerHTML = `
    <h3>${esc(title)}</h3>
    <div class="where">${esc(sub)}: ${members.length} ${members.length === 1 ? ONE : MANY}</div>
    <div class="tiles">
      <div class="tile"><b>${internal}</b><span>Uses inside</span><small>cohesion</small></div>
      <div class="tile"><b>${sum(outs)} / ${sum(ins)}</b><span>Out / in</span><small>uses across the border</small></div>
    </div>
    <div class="read"><p>A group with many uses inside and few across its border is <b>cohesive</b>. A group with many incoming uses is a <b>layer that others rely on</b>.</p></div>
    <h4>Members, by fan-in</h4>
    <ul class="list">${members.slice(0, 20).map(i => itemHtml(i)).join('')}</ul>
    ${members.length > 20 ? `<p class="empty">and ${members.length - 20} more</p>` : ''}
    <h4>Uses these groups (out)</h4>${groupList(outs)}
    <h4>Used by these groups (in)</h4>${groupList(ins)}`;
  wire(pane);
}

/* ---- toolbar, legend, search ---- */
(function chrome() {
  const counts = new Map();
  nodes.forEach(n => counts.set(n.c, (counts.get(n.c) || 0) + 1));
  [...counts.entries()].sort((a, b) => b[1] - a[1]).forEach(([c, v]) => {
    const b = document.createElement('button'); b.className = 'chip'; b.dataset.c = c; b.setAttribute('aria-pressed', 'false');
    b.innerHTML = `<i></i>${esc(G.tops[c])} <span>${v}</span>`;
    b.addEventListener('click', () => sel.color(c));
    $('legend').appendChild(b);
  });
  const labels = nodes.map((n, i) => `${n.l} — ${n.s || G.groups[n.g].l}${nodes.some((m, j) => j !== i && m.l === n.l && (m.s || G.groups[m.g].l) === (n.s || G.groups[n.g].l)) ? ' #' + i : ''}`);
  $('names').innerHTML = labels.map(l => `<option value="${esc(l)}"></option>`).join('');
  $('b-about').addEventListener('click', () => toggle('about'));
  $('about').querySelectorAll('[data-close]').forEach(b => b.addEventListener('click', () => toggle(null)));
  $('matrix').querySelectorAll('[data-close]').forEach(b => b.addEventListener('click', () => toggle(null)));
  const input = document.querySelector('input[type=search]');
  input.addEventListener('change', () => { const i = labels.indexOf(input.value); if (i >= 0) { sel.node(i); input.blur(); } });
  document.querySelectorAll('#modes [data-mode]').forEach(b => b.addEventListener('click', () => {
    go({ ...state, mode: b.dataset.mode }, { replace: true, keepView: true });
  }));
  $('hide-edges').addEventListener('change', ev => { hideEdges = ev.target.checked; invalidate(); });
  $('z-in').addEventListener('click', () => zoomAt(1.4, W / 2, H / 2));
  $('z-out').addEventListener('click', () => zoomAt(1 / 1.4, W / 2, H / 2));
  $('z-fit').addEventListener('click', () => fit(true));
  $('back').addEventListener('click', () => step(-1));
  $('fwd').addEventListener('click', () => step(1));
  $('home').addEventListener('click', clearSel);
  /* Sidebar: hide it to give the map the full width. */
  const main = document.querySelector('.main'), side = $('b-side');
  const setSide = (show, save) => {
    main.classList.toggle('nosidebar', !show); side.setAttribute('aria-pressed', show ? 'true' : 'false');
    if (save) { try { localStorage.setItem('vibi-graph-sidebar', show ? '1' : '0'); } catch (e) { /* private mode */ } }
    requestAnimationFrame(() => { resize(); });
  };
  side.addEventListener('click', () => setSide(main.classList.contains('nosidebar'), true));
  try { if (localStorage.getItem('vibi-graph-sidebar') === '0') setSide(false, false); } catch (e) { /* ignore */ }
  window.addEventListener('keydown', ev => {
    if (ev.target.tagName === 'INPUT') return;
    if (ev.key === 'Escape') { if (!toggle(null, true)) clearSel(); }
    else if (ev.key === 's' && !ev.metaKey && !ev.ctrlKey) side.click();
    else if (ev.key === '+' || ev.key === '=') zoomAt(1.4, W / 2, H / 2);
    else if (ev.key === '-') zoomAt(1 / 1.4, W / 2, H / 2);
    else if (ev.altKey && ev.key === 'ArrowLeft') { ev.preventDefault(); step(-1); }
    else if (ev.altKey && ev.key === 'ArrowRight') { ev.preventDefault(); step(1); }
  });
  if (KEY === 'modules') { $('b-matrix').hidden = false; $('b-matrix').addEventListener('click', () => toggle('matrix')); buildMatrix(); }
})();
function toggle(which, query) {
  const open = ['about', 'matrix'].find(id => $(id).classList.contains('open'));
  if (query) { if (open) toggle(null); return !!open; }
  ['about', 'matrix'].forEach(id => $(id).classList.toggle('open', id === which && open !== which));
  return !!open;
}
function updateChips() {
  document.querySelectorAll('.chip').forEach(c => c.setAttribute('aria-pressed', state.t === 'c' && +c.dataset.c === state.i ? 'true' : 'false'));
}
function buildMatrix() {
  const tops = G.tops, count = tops.map(() => tops.map(() => 0)), used = new Set();
  G.edges.forEach(([f, t, w]) => { const a = nodes[f].c, b = nodes[t].c; if (a !== b) { count[a][b] += w; used.add(a); used.add(b); } });
  const rows = tops.map((_, i) => i).filter(i => used.has(i)).sort((a, b) => count[b].reduce((s, x) => s + x, 0) - count[a].reduce((s, x) => s + x, 0));
  const max = Math.max(1, ...count.flat().map(x => Math.log(1 + x)));
  let html = '<table class="matrix"><thead><tr><th></th>' + rows.map(c => `<th>${esc(tops[c])}</th>`).join('') + '</tr></thead><tbody>';
  for (const a of rows) {
    html += `<tr><th class="r">${esc(tops[a])}</th>`;
    for (const b of rows) {
      const v = count[a][b];
      html += a === b ? '<td class="diag">·</td>' : !v ? '<td class="z">0</td>'
        : `<td style="--v:${Math.round(8 + 80 * Math.log(1 + v) / max)}" title="${esc(tops[a])} → ${esc(tops[b])}: ${v}">${v}</td>`;
    }
    html += '</tr>';
  }
  $('matrix-body').innerHTML = html + '</tbody></table>';
}

/* ---- pointer input ---- */
(function input() {
  let down = null;
  const rect = () => cv.getBoundingClientRect();
  const world = ev => { const r = rect(); return [(ev.clientX - r.left - view.tx) / view.k, (ev.clientY - r.top - view.ty) / view.k]; };
  const hit = ev => {
    const [wx, wy] = world(ev), node = nodeAt(wx, wy, 3 / view.k);
    if (node !== null) return { n: node };
    const gfs = (G.font + 1.5), found = G.groups.findIndex(g => g.b && Math.abs(wx - g.b[0]) < g.l.length * gfs * 0.42 && Math.abs(wy - (g.b[1] - g.b[2] - 6 - gfs * 0.3)) < gfs * 0.7);
    return found >= 0 ? { g: found } : {};
  };
  cv.addEventListener('pointerdown', ev => {
    if (ev.button !== 0) return;
    cancelAnimationFrame(anim);
    down = { x: ev.clientX, y: ev.clientY, tx: view.tx, ty: view.ty, moved: false, hit: hit(ev) };
    cv.setPointerCapture(ev.pointerId);
  });
  cv.addEventListener('pointermove', ev => {
    if (down) {
      const dx = ev.clientX - down.x, dy = ev.clientY - down.y;
      if (!down.moved && Math.hypot(dx, dy) > 4) { down.moved = true; cv.classList.add('drag'); $('tip').style.display = 'none'; }
      if (down.moved) { view = { k: view.k, tx: down.tx + dx, ty: down.ty + dy }; invalidate(); }
      return;
    }
    const h = hit(ev);
    cv.classList.toggle('over', h.n !== undefined || h.g !== undefined);
    setHover(h.n === undefined ? null : h.n);
    showTip(ev, h.n === undefined ? null : h.n);
  });
  cv.addEventListener('pointerup', ev => {
    if (!down) return;
    const d = down; down = null; cv.classList.remove('drag');
    if (d.moved) return;
    if (d.hit.n !== undefined) sel.node(d.hit.n);
    else if (d.hit.g !== undefined) sel.group(d.hit.g);
    else if (state.t !== 'home') clearSel();
  });
  cv.addEventListener('pointerleave', () => { if (!down) { setHover(null); $('tip').style.display = 'none'; } });
  cv.addEventListener('wheel', ev => {
    ev.preventDefault();
    const r = rect();
    if (ev.ctrlKey || ev.metaKey) zoomAt(Math.exp(-ev.deltaY * 0.01), ev.clientX - r.left, ev.clientY - r.top);
    else { cancelAnimationFrame(anim); view = { k: view.k, tx: view.tx - ev.deltaX, ty: view.ty - ev.deltaY }; invalidate(); }
  }, { passive: false });
  function showTip(ev, i) {
    const tip = $('tip');
    if (i === null) { tip.style.display = 'none'; return; }
    const n = nodes[i], r = stage.getBoundingClientRect();
    tip.innerHTML = `<b>${esc(n.l)}</b><span class="m">${esc(n.d)}</span><br>used by ${n.fi} · uses ${n.fo} · blast radius ${n.b}`;
    tip.style.display = 'block';
    tip.style.left = Math.max(4, Math.min(ev.clientX - r.left + 14, r.width - tip.offsetWidth - 8)) + 'px';
    tip.style.top = Math.max(4, Math.min(ev.clientY - r.top + 14, r.height - tip.offsetHeight - 8)) + 'px';
  }
})();

/* A read-only view of the state, for tests and for the browser console. */
window.vibiGraph = { nodes, get view() { return view; }, get state() { return state; }, get pos() { return pos; }, get maxPos() { return maxPos; }, draw };

/* ---- start ---- */
readTheme();
mq.addEventListener('change', () => { readTheme(); invalidate(); });
new ResizeObserver(() => { const first = W === 1; resize(); if (first) fit(false); }).observe(stage);
resize();
view = computeFit();
const start = parseHash();
history.scrollRestoration = 'manual';
try { history.replaceState({ pos: 0 }, '', location.href); } catch (e) { internal = true; }
entries[0] = start;
state = { ...start };
syncMode(); deriveSelection(); render(start); updateChips(); updateNav();
if (start.t === 'n') focusNode(start.i);
try {
  if (!localStorage.getItem('vibi-graph-about-' + KEY)) { toggle('about'); localStorage.setItem('vibi-graph-about-' + KEY, '1'); }
} catch (e) { /* ignore */ }
}
})();
