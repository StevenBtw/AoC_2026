"""Advent of Code 2026 - Day 7: Shovel (least squares over a dependency graph).

Instruction, run from root of repo:

    uv run day07/part1.py

Puzzle input goes in day07/input.txt (gitignored).
"""

import re
from pathlib import Path

import numpy as np
from sklearn.feature_extraction import DictVectorizer
from sklearn.linear_model import LinearRegression

# Input file
INPUT_FILE = Path(__file__).with_name("input.txt")

# Instruction line patterns, tried in order
PATTERNS = [
    (re.compile(r"^([A-Z]+) is at ([+-]?\d+),([+-]?\d+)$"), "at"),
    (re.compile(r"^([A-Z]+) is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)$"), "from"),
    (re.compile(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$"), "between"),
]

# Parse instructions into equations
def parse_input(text: str) -> dict[str, tuple[dict[str, float], list[float], list[str]]]:
    """Return {node: (feature_row, target_xy, dependencies)}."""
    equations = {}
    for line in text.strip().splitlines():
        line = line.strip()
        if not line:
            continue

        for pattern, kind in PATTERNS:
            if m := pattern.match(line):
                if kind == "at":
                    node, x, y = m.group(1), int(m.group(2)), int(m.group(3))
                    equations[node] = ({node: 1.0}, [x, y], [])
                elif kind == "from":
                    node, dx, dy, src = m.group(1), int(m.group(2)), int(m.group(3)), m.group(4)
                    equations[node] = ({node: 1.0, src: -1.0}, [dx, dy], [src])
                elif kind == "between":
                    node, a, b = m.group(1), m.group(2), m.group(3)
                    equations[node] = ({node: 1.0, a: -0.5, b: -0.5}, [0, 0], [a, b])
                break
        else:
            raise ValueError(f"Unrecognized instruction: {line!r}")

    return equations

# Walk backward from the target to keep only its dependency subgraph
def prune_to_target(equations: dict, target: str = "SHOVEL") -> tuple[list[dict], np.ndarray]:
    """Return (feature_rows, target_xy) for the target's dependency subgraph."""
    visited = set()
    stack = [target]
    rows, targets = [], []

    while stack:
        node = stack.pop()
        if node in visited:
            continue
        visited.add(node)
        row, xy, deps = equations[node]
        rows.append(row)
        targets.append(xy)
        stack.extend(deps)

    return rows, np.array(targets, dtype=float)

# Solve for the target's coordinates
def solve(text: str, target: str = "SHOVEL") -> tuple[int, int]:
    equations = parse_input(text)
    rows, Y = prune_to_target(equations, target)
    vec = DictVectorizer(sparse=False)
    X = vec.fit_transform(rows)
    model = LinearRegression(fit_intercept=False).fit(X, Y)
    max_err = np.max(np.abs(model.predict(X) - Y))
    assert max_err < 1e-6, f"High residual error: {max_err}"

    coords = dict(zip(vec.feature_names_, model.coef_.T))
    x, y = coords[target].round().astype(int)
    return int(x), int(y)


def main() -> None:
    if not INPUT_FILE.exists():
        raise SystemExit(f"Puzzle input not found: {INPUT_FILE} (gitignored)")

    example = """
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"""
    assert solve(example) == (10185, 13797)

    x, y = solve(INPUT_FILE.read_text())
    print(f"Part 1: {x},{y}")


if __name__ == "__main__":
    main()
