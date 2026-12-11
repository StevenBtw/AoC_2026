export type GameMap = { w: number; h: number; cells: string; robots: number[]; shelters: number[]; complexity: number };
export type TrailState = 'open' | 'best' | 'off';

export const isOpen = (m: GameMap, i: number) => m.cells[i] !== '#';

export function neighbours(m: GameMap, i: number): number[] {
  const x = i % m.w;
  const out: number[] = [];
  if (x > 0) out.push(i - 1);
  if (x < m.w - 1) out.push(i + 1);
  if (i >= m.w) out.push(i - m.w);
  if (i + m.w < m.cells.length) out.push(i + m.w);
  return out;
}

export function distances(m: GameMap, sources: number[], blocked: Set<number> = new Set()): Int32Array {
  const d = new Int32Array(m.cells.length).fill(-1);
  const queue = [...sources];
  for (const s of sources) d[s] = 0;
  for (let q = 0; q < queue.length; q++) {
    const i = queue[q];
    for (const n of neighbours(m, i)) {
      if (d[n] < 0 && isOpen(m, n) && !blocked.has(n)) {
        d[n] = d[i] + 1;
        queue.push(n);
      }
    }
  }
  return d;
}

export function parseMaps(text: string): { maps: GameMap[]; skipped: number } {
  const blocks = text
    .replace(/\r/g, '')
    .split(/\n[ \t]*\n/)
    .map((block) => block.split('\n').map((l) => l.trimEnd()).filter((l) => l.trim()))
    .filter((lines) => lines.length);
  const maps: GameMap[] = [];
  let skipped = 0;
  for (const lines of blocks) {
    const w = lines.reduce((m, l) => Math.max(m, l.length), 0);
    const cells = lines.map((l) => l.padEnd(w, '#')).join('').replace(/[^.@S]/g, '#');
    const robots: number[] = [];
    const shelters: number[] = [];
    for (let i = 0; i < cells.length; i++) {
      if (cells[i] === '@') robots.push(i);
      if (cells[i] === 'S') shelters.push(i);
    }
    const map: GameMap = { w, h: lines.length, cells, robots, shelters, complexity: 0 };
    const d = distances(map, shelters);
    if (!robots.length || robots.length > shelters.length || robots.some((r) => d[r] < 0)) {
      skipped++;
      continue;
    }
    map.complexity = robots.reduce((sum, r) => sum + d[r], 0);
    maps.push(map);
  }
  maps.sort((x, y) => x.complexity - y.complexity || x.cells.length - y.cells.length);
  return { maps, skipped };
}

export function stepTrail(m: GameMap, trail: number[], cell: number, blocked: Set<number>): void {
  const at = trail[trail.length - 1];
  if (cell !== at && isOpen(m, cell) && !blocked.has(cell) && neighbours(m, at).includes(cell)) trail.push(cell);
}

export function trailState(trail: number[], freeShelters: number[], dist: Int32Array): TrailState {
  const steps = trail.length - 1;
  const at = trail[steps];
  if (dist[at] < 0 || steps + dist[at] > dist[trail[0]]) return 'off';
  return freeShelters.includes(at) ? 'best' : 'open';
}
