import './style.css';
import { distances, isOpen, neighbours, parseMaps, stepTrail, trailState, type GameMap, type TrailState } from './map.ts';
import { createRenderer } from './render.ts';

type Robot = { start: number; trail: number[]; state: TrailState; locked: boolean; returning: boolean };
type Drag = { robot: Robot; free: number[]; blocked: Set<number>; dist: Int32Array };
type RGBA = [number, number, number, number];

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const canvas = $<HTMLCanvasElement>('map');
const fileInput = $<HTMLInputElement>('file');
const status = $('status');
const levelLabel = $('level');
const prev = $<HTMLButtonElement>('prev');
const next = $<HTMLButtonElement>('next');
const reset = $<HTMLButtonElement>('reset');
const themeButton = $<HTMLButtonElement>('theme');
const movesLabel = $('moves');
const banner = $<HTMLDialogElement>('banner');
const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)');

let maps: GameMap[] = [];
let level = 0;
let robots: Robot[] = [];
let drag: Drag | null = null;
let active = 0;
let mapMoves: number[] = [];
const cleared = new Set<number>();
let cheating = false;
let colors = readColors();

const say = (text: string) => (status.textContent = text);
const map = () => maps[level] as GameMap | undefined;
const end = (r: Robot) => r.trail[r.trail.length - 1];
const movable = () => robots.filter((r) => !r.locked && !r.returning);

const renderer = await createRenderer(canvas).catch(() => null);
if (!renderer) {
  say('This browser has no WebGPU, so the map cannot be drawn. Recent Chrome, Edge and Safari have it.');
  $<HTMLButtonElement>('load').disabled = true;
} else {
  say('Load your map in a .txt file to start. Each map in the file becomes a level, easiest first.');
}

// Theme: dark mode first obvisously 

function readColors() {
  const css = getComputedStyle(document.documentElement);
  const get = (name: string): RGBA => {
    const hex = css.getPropertyValue(name).trim().slice(1);
    return [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).concat(1) as RGBA;
  };
  return { wall: get('--wall'), frost: get('--frost'), tile: get('--tile'), accent: get('--accent'), success: get('--success'), warning: get('--warning') };
}

function syncThemeButton() {
  const dark = document.documentElement.dataset.theme === 'dark';
  themeButton.textContent = dark ? 'Light' : 'Dark';
  themeButton.setAttribute('aria-label', `Switch to ${dark ? 'light' : 'dark'} theme`);
}
syncThemeButton();
themeButton.onclick = () => {
  const theme = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
  document.documentElement.dataset.theme = theme;
  localStorage.setItem('theme', theme);
  colors = readColors();
  syncThemeButton();
};

// Levels

$('load').onclick = () => cheating || fileInput.click();
fileInput.onchange = async () => {
  const file = fileInput.files?.[0];
  fileInput.value = '';
  if (!file) return;
  if (file.size > 2_000_000) return say('That file is over 2 MB. Map files are plain text and much smaller.');
  const parsed = parseMaps(await file.text());
  if (!parsed.maps.length) {
    return say('No playable maps in that file. A map is a block of #, ., @ and S lines, with blank lines between maps.');
  }
  maps = parsed.maps;
  $<HTMLDetailsElement>('story').open = false;
  mapMoves = maps.map(() => 0);
  showMoves();
  saved = [];
  cleared.clear();
  banner.close();
  load(0);
  if (parsed.skipped) say(`${status.textContent} ${parsed.skipped} map(s) were skipped: a robot there cannot reach a shelter.`);
};

function load(i: number, fresh = false) {
  level = i;
  const m = map()!;
  robots = (!fresh && saved[i]) || m.robots.map((start) => ({ start, trail: [start], state: 'open', locked: false, returning: false }));
  saved[i] = robots;
  drag = null;
  active = 0;
  levelLabel.textContent = `Map ${i + 1} of ${maps.length}`;
  prev.disabled = i === 0;
  next.disabled = i === maps.length - 1;
  next.classList.toggle('ready', cleared.has(i));
  reset.disabled = false;
  layout();
  say('Drag each robot along the dots to a shelter. The shortest route, with no wrong turns, locks it in.');
}

prev.onclick = () => cheating || load(level - 1);
next.onclick = () => cheating || load(level + 1);
reset.onclick = () => {
  if (cheating) return;
  mapMoves[level] = 0;
  showMoves();
  cleared.delete(level);
  load(level, true);
};

function showMoves() {
  const product = mapMoves.includes(0) ? '…' : String(mapMoves.reduce((p, n) => p * BigInt(n), 1n));
  movesLabel.textContent = `${mapMoves.map((n) => n || '…').join(' × ')} = ${product}`;
}

function layout() {
  const m = map();
  if (!m || !renderer) return;
  const stage = $('stage');
  const height = innerHeight - stage.getBoundingClientRect().top - 96;
  const cell = Math.max(6, Math.floor(Math.min(stage.clientWidth / m.w, height / m.h)));
  renderer.resize(m.w, m.h, cell);
}
addEventListener('resize', layout);

// Dragging

function begin(robot: Robot) {
  const m = map()!;
  const blocked = new Set(robots.filter((r) => r.locked).map(end));
  const free = m.shelters.filter((c) => !blocked.has(c));
  const dist = distances(m, free, blocked);
  drag = { robot, free, blocked, dist };
}

function advance(cell: number) {
  if (!drag) return;
  const r = drag.robot;
  const before = r.trail.length;
  stepTrail(map()!, r.trail, cell, drag.blocked);
  if (r.trail.length > before) {
    mapMoves[level]++;
    showMoves();
  }
  r.state = trailState(r.trail, drag.free, drag.dist);
  if (r.state === 'best') {
    r.locked = true;
    drag = null;
    const safe = robots.filter((x) => x.locked).length;
    say(safe === robots.length ? 'Map cleared. Every robot is safe in a shelter.' : `Sheltered by the shortest route. ${safe} of ${robots.length} robots safe.`);
    if (safe === robots.length) clearedMap();
  } else if (r.state === 'off' && r.trail.length - 2 + drag.dist[r.trail[r.trail.length - 2]] === drag.dist[r.start]) {
    say('Off the shortest route. Let go and the robot walks back to try again.');
  }
}

function clearedMap() {
  cleared.add(level);
  next.classList.add('ready');
  if (cleared.size < maps.length) {
    if (!next.disabled && !cheating) next.focus();
    return;
  }
  const score = mapMoves.reduce((p, n) => p * BigInt(n), 1n);
  const least = maps.reduce((p, m) => p * BigInt(m.complexity), 1n);
  $('banner-text').textContent = `Moves on each map multiplied: ${mapMoves.join(' × ')} = ${score}. ${score === least ? 'That is the least possible.' : `The least possible is ${least}.`}`;
  banner.showModal();
}

// Off the route: walk back. Still on a shortest route: stay put and carry on later.
function release() {
  if (!drag) return;
  if (drag.robot.state === 'off') drag.robot.returning = true;
  drag = null;
}

function cellAt(e: PointerEvent) {
  const m = map()!;
  const rect = canvas.getBoundingClientRect();
  return { x: ((e.clientX - rect.left) / rect.width) * m.w, y: ((e.clientY - rect.top) / rect.height) * m.h };
}

function indexAt(x: number, y: number) {
  const m = map()!;
  return x < 0 || y < 0 || x >= m.w || y >= m.h ? -1 : Math.floor(y) * m.w + Math.floor(x);
}

canvas.addEventListener('pointerdown', (e) => {
  if (!map() || cheating) return;
  const { x, y } = cellAt(e);
  const robot = movable().find((r) => end(r) === indexAt(x, y));
  if (!robot) return;
  canvas.setPointerCapture(e.pointerId);
  begin(robot);
});

// Distance from the robot's centre, in blocks, before it steps: about halfway into the next block.
const STEP_AT = 0.95;

canvas.addEventListener('pointermove', (e) => {
  if (!drag) return;
  const m = map()!;
  const { x, y } = cellAt(e);
  // Step a block at a time toward the pointer, along the axis it leads on, then the other one at corners.
  // Only that axis counts, so a pointer a little beside the path still drags the robot.
  for (let guard = 0; drag && guard < m.cells.length; guard++) {
    const r = drag.robot;
    const at = end(r);
    const ax = at % m.w;
    const ay = Math.floor(at / m.w);
    const dx = x - ax - 0.5;
    const dy = y - ay - 0.5;
    const axes = [[Math.sign(dx), 0, dx], [0, Math.sign(dy), dy]];
    if (Math.abs(dy) > Math.abs(dx)) axes.reverse();
    const before = r.trail.length;
    for (const [sx, sy, d] of axes) {
      const cell = indexAt(ax + sx + 0.5, ay + sy + 0.5);
      if (Math.abs(d) < STEP_AT || cell < 0 || !isOpen(m, cell) || drag.blocked.has(cell)) continue;
      advance(cell);
      break;
    }
    if (r.trail.length === before) break;
  }
});

canvas.addEventListener('pointerup', release);
canvas.addEventListener('pointercancel', release);

// Keyboard: arrows move the selected robot, N picks the next one, Escape or Enter lets go.
canvas.addEventListener('keydown', (e) => {
  const m = map();
  if (!m || cheating) return;
  const delta = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
  if (delta) {
    e.preventDefault();
    if (!drag) {
      const list = movable();
      if (!list.length) return;
      begin(list[active % list.length]);
    }
    const at = end(drag!.robot);
    advance(indexAt((at % m.w) + delta[0], Math.floor(at / m.w) + delta[1]));
  } else if (e.key === 'n' || e.key === 'N') {
    release();
    active++;
  } else if (e.key === 'Escape' || e.key === 'Enter') {
    release();
  }
});

// Cheat: typing KONAMI anywhere drives every robot to a shelter, map after map

let typed = '';
addEventListener('keydown', (e) => {
  if (e.key.length !== 1) return;
  typed = (typed + e.key.toUpperCase()).slice(-6);
  if (typed === 'KONAMI' && maps.length && !cheating) autoplay();
});

const sleep = (ms: number) => new Promise((done) => setTimeout(done, reduceMotion.matches ? 0 : ms));

async function autoplay() {
  cheating = true;
  release();
  for (let i = 0; i < maps.length; i++) {
    if (cleared.has(i)) continue;
    if (i !== level) load(i); // the current map keeps the progress already made
    say('KONAMI: driving every robot to a shelter.');
    await sleep(400);
    for (const robot of robots) {
      if (robot.locked) continue;
      if (robot.returning) Object.assign(robot, { returning: false, state: 'open', trail: [robot.start] });
      begin(robot);
      while (drag) {
        const at = end(robot);
        const d = drag.dist;
        const step = d[at] > 0 ? neighbours(map()!, at).find((n) => d[n] === d[at] - 1) : undefined;
        if (step === undefined) break; // at a shelter or none reachable; parseMaps keeps unsolvable maps out
        advance(step);
        await sleep(28);
      }
      drag = null;
    }
    await sleep(600);
  }
  cheating = false;
}

// Frame loop

let lastStep = 0;
function frame(t: number) {
  // Walk back one cell every 28 ms, or at once when reduced motion is on.
  if (t - lastStep > 28) {
    lastStep = t;
    for (const r of robots) {
      if (!r.returning) continue;
      if (reduceMotion.matches) r.trail.length = 1;
      else r.trail.pop();
      if (r.trail.length === 1) {
        Object.assign(r, { returning: false, state: 'open' });
        say('Back at the start. Try another way.');
      }
    }
  }
  draw();
  requestAnimationFrame(frame);
}

function draw() {
  const m = map();
  if (!m || !renderer) return;
  const data: number[] = [];
  const push = (i: number, inset: number, color: RGBA, sprite: number, size = 1, offset = 0) =>
    data.push((i % m.w) + inset + offset, Math.floor(i / m.w) + inset + offset, size - 2 * inset, size - 2 * inset, ...color, sprite);
  const fade = (c: RGBA, a: number): RGBA => [c[0], c[1], c[2], a];

  for (let i = 0; i < m.cells.length; i++) {
    if (m.cells[i] === '#') push(i, 0.08, colors.frost, 2);
    else push(i, 0.06, colors.tile, -1);
  }
  for (const r of robots) {
    const color = r.locked || r.state === 'best' ? colors.success : r.state === 'off' ? colors.warning : colors.accent;
    for (const i of r.trail) push(i, 0.06, color, -1);
  }
  const list = movable();
  if (document.activeElement === canvas && list.length && !drag) push(end(list[active % list.length]), 0, fade(colors.accent, 0.9), -1);
  for (const c of m.shelters) push(c, 0, [1, 1, 1, 1], 1);
  for (const r of robots) {
    if (r.locked) push(end(r), 0, [1, 1, 1, 1], 0, 0.6, 0.45);
    else push(end(r), 0, [1, 1, 1, 1], 0);
  }
  renderer.draw(new Float32Array(data), { r: colors.wall[0], g: colors.wall[1], b: colors.wall[2], a: 1 });
}

requestAnimationFrame(frame);