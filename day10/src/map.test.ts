import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { distances, parseMaps, stepTrail, trailState } from './map.ts';

const tiny = ['#####', '#@.S#', '#.#.#', '#...#', '#####'].join('\n');
const tree = ['#####', '#@.S#', '#.###', '#####'].join('\n');

test('shortest route is best, a detour or wrong turn is off', () => {
  const [m] = parseMaps(tiny).maps;
  const dist = distances(m, m.shelters);
  assert.equal(dist[m.robots[0]], 2);
  assert.equal(trailState([6, 7, 8], m.shelters, dist), 'best');
  assert.equal(trailState([6, 7], m.shelters, dist), 'open');
  assert.equal(trailState([6, 11], m.shelters, dist), 'off');
  assert.equal(trailState([6, 11, 16, 17, 18, 13, 8], m.shelters, dist), 'off');
  const [t] = parseMaps(tree).maps;
  const td = distances(t, t.shelters);
  assert.equal(trailState([6, 11, 6, 7, 8], t.shelters, td), 'off');
});

test('trail rejects walls, jumps and occupied shelters, and records backing up', () => {
  const [m] = parseMaps(tiny).maps;
  const trail = [6];
  stepTrail(m, trail, 1, new Set()); // wall
  stepTrail(m, trail, 8, new Set()); // not adjacent
  stepTrail(m, trail, 6, new Set()); // same cell
  assert.deepEqual(trail, [6]);
  stepTrail(m, trail, 7, new Set());
  stepTrail(m, trail, 8, new Set([8])); // occupied shelter
  assert.deepEqual(trail, [6, 7]);
  stepTrail(m, trail, 6, new Set());
  assert.deepEqual(trail, [6, 7, 6]);
});

test('input file loads as levels, easiest first', () => {
  const { maps, skipped } = parseMaps(readFileSync(new URL('../input.txt', import.meta.url), 'utf8'));
  assert.equal(skipped, 0);
  assert.equal(maps.length, 5);
  for (let i = 1; i < maps.length; i++) assert.ok(maps[i - 1].complexity <= maps[i].complexity);
});

test('unsolvable maps are skipped', () => {
  assert.equal(parseMaps('###\n#@#\n###\n\n#####\n#@#S#\n#####').skipped, 2);
});
