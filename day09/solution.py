"""Advent of Code 2026 - Day 9: solvOR.

Instruction, run from root of repo:

    uv run day09/solution.py

Puzzle input goes in day09/input.txt
"""

from itertools import combinations
from pathlib import Path

import solvor

INPUT_FILE = Path(__file__).with_name("input.txt")

OPEN = {"|": "UD", "-": "LR", "F": "DR", "7": "DL", "L": "UR", "J": "UL"}
SHAPE = {frozenset(sides): s for s, sides in OPEN.items()}
STEP = {"U": (-1, 0), "D": (1, 0), "L": (0, -1), "R": (0, 1)}
BACK = dict(zip("UDLR", "DURL"))
BASE = {"|": 2, "-": 3, "F": 5, "7": 7, "L": 11, "J": 13}  # print ms

def model(lines: list[str]):
    R, C = len(lines), len(lines[0])
    edge, sides, clauses = {}, {}, []
    for r, c in ((r, c) for r in range(R) for c in range(C) if lines[r][c] == "."):
        sides[r, c] = {}
        for d, (dr, dc) in STEP.items():
            x = sides[r, c][d] = edge.setdefault((2 * r + dr, 2 * c + dc), len(edge) + 1)
            nb = lines[r + dr][c + dc] if 0 <= r + dr < R and 0 <= c + dc < C else "#"
            if nb != ".":
                clauses.append([x if BACK[d] in OPEN.get(nb, "") else -x])
        for trio in combinations(sides[r, c].values(), 3):
            clauses += [list(trio), [-x for x in trio]]
    return sides, clauses

def print_time(grid) -> int:
    return sum(
        BASE[ch] * (1 + r + 1000 * c)
        for r, row in enumerate(grid)
        for c, ch in enumerate(row)
        if ch in BASE
    )

def part1(lines: list[str]):
    sides, clauses = model(lines)
    forced = solvor.unit_propagate(clauses)
    assert forced.ok, "the known tiles contradict each other"
    grid = [list(row) for row in lines]
    for (r, c), edges in sides.items():
        if shape := SHAPE.get(frozenset(d for d, x in edges.items() if forced.solution.get(x))):
            grid[r][c] = shape
    return print_time(grid)

def find_loops(grid: list[list[str]]) -> list[set[tuple[int, int]]]:
    R, C = len(grid), len(grid[0])
    seen, loops = set(), []
    for r in range(R):
        for c in range(C):
            if grid[r][c] in OPEN and (r, c) not in seen:
                loop, stack = set(), [(r, c)]
                while stack:
                    cr, cc = stack.pop()
                    if (cr, cc) in loop:
                        continue
                    loop.add((cr, cc))
                    for d in OPEN[grid[cr][cc]]:
                        dr, dc = STEP[d]
                        stack.append((cr + dr, cc + dc))
                seen |= loop
                loops.append(loop)
    return loops


def part2(lines: list[str]):
    sides, clauses = model(lines)
    while True:
        res = solvor.solve_sat(clauses)
        assert res.ok, "no single-loop solution exists"
        grid = [list(row) for row in lines]
        for (r, c), edges in sides.items():
            grid[r][c] = SHAPE[
                frozenset(d for d, x in edges.items() if res.solution.get(x))
            ]
        loops = find_loops(grid)
        if len(loops) == 1:
            return print_time(grid)
        for loop in loops:
            clauses.append([
                x
                for r, c in loop
                if (r, c) in sides
                for d, x in sides[r, c].items()
                if (r + STEP[d][0], c + STEP[d][1]) not in loop
            ])

if __name__ == "__main__":
    lines = INPUT_FILE.read_text().strip().splitlines()
    print("Part 1:", part1(lines))
    print("Part 2:", part2(lines))