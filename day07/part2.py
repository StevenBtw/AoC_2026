"""Advent of Code 2026 - Day 7: Shovel and the giant X (least squares over a dependency graph).

Instruction, run from root of repo:

    uv run day07/part1.py

Puzzle input goes in day07/input.txt (gitignored obviously).
"""

import re
from pathlib import Path

import numpy as np
from sklearn.feature_extraction import DictVectorizer
from sklearn.linear_model import LinearRegression, RANSACRegressor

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


# Check if a node's dependency chain terminates at 'is at' anchors
def is_solvable(node: str, equations: dict, state: dict) -> bool:
    if node in state:
        return state[node] == 2
    if node not in equations:
        return False
    state[node] = 1  # visiting (cycle)
    _, _, deps = equations[node]
    if all(is_solvable(d, equations, state) for d in deps):
        state[node] = 2
        return True
    state[node] = -1
    return False


def get_solvable_nodes(equations: dict) -> list[str]:
    """Return all nodes whose dependency chains terminate at valid 'is at' anchors."""
    state = {}  # 1 = visiting (cycle), 2 = solvable, -1 = unsolvable
    return [node for node in equations if is_solvable(node, equations, state)]


# Walk backward from the target to keep only its dependency subgraph
def prune_to_target(equations: dict, target: str = "SHOVEL") -> tuple[list[dict], list[list[float]]]:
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

    return rows, targets


# Fit node positions over the given equations with least squares
def fit_positions(rows: list[dict], targets: list[list[float]]) -> dict[str, np.ndarray]:
    """Return {node: (x, y)}. No intercept: every row is a difference."""
    vec = DictVectorizer(sparse=False)
    X = vec.fit_transform(rows)
    Y = np.array(targets, dtype=float)
    model = LinearRegression(fit_intercept=False).fit(X, Y)

    # Sanity check: verify the system was exact and full-rank
    max_err = np.max(np.abs(model.predict(X) - Y))
    assert max_err < 1e-6, f"High residual error: {max_err}"

    return dict(zip(vec.feature_names_, model.coef_.T))


# Solve for the target's coordinates
def solve_part1(text: str, target: str = "SHOVEL") -> tuple[int, int]:
    equations = parse_input(text)
    rows, targets = prune_to_target(equations, target)
    coords = fit_positions(rows, targets)
    x, y = coords[target].round().astype(int)
    return int(x), int(y)


# Robustly fit one line y = mx + b through the points
def fit_line(xs: np.ndarray, ys: np.ndarray) -> tuple[float, float, np.ndarray]:
    """Return (slope, intercept, inlier_mask). residual_threshold tolerates integer rounding."""
    ransac = RANSACRegressor(residual_threshold=2.0, max_trials=1000, random_state=42)
    ransac.fit(xs, ys)
    m = ransac.estimator_.coef_[0]
    b = ransac.estimator_.intercept_
    return m, b, ransac.inlier_mask_


# Find the coordinates of the giant X
def solve_part2(text: str) -> tuple[int, int]:
    equations = parse_input(text)
    solvable = get_solvable_nodes(equations)

    # All solved 2D points from the solvable subgraph: shape (n_points, 2)
    rows = [equations[n][0] for n in solvable]
    targets = [equations[n][1] for n in solvable]
    pts = np.array(list(fit_positions(rows, targets).values())).round()
    xs, ys = pts[:, [0]], pts[:, 1]

    # Fit one arm of the X, mask out its inliers, then fit the other arm
    m1, b1, inliers1 = fit_line(xs, ys)
    m2, b2, inliers2 = fit_line(xs[~inliers1], ys[~inliers1])
    print(f"Line 1: y = {m1:.4f}x + {b1:.2f} ({inliers1.sum()} inliers)")
    print(f"Line 2: y = {m2:.4f}x + {b2:.2f} ({inliers2.sum()} inliers)")

    # Intersect the two lines
    x_int = (b2 - b1) / (m1 - m2)
    y_int = m1 * x_int + b1
    return int(round(x_int)), int(round(y_int))


def main() -> None:
    if not INPUT_FILE.exists():
        raise SystemExit(f"Puzzle input not found: {INPUT_FILE} (gitignored)")

    # Example from the puzzle description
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
    assert solve_part1(example) == (10185, 13797)

    text = INPUT_FILE.read_text()
    x, y = solve_part1(text)
    print(f"Part 1: {x},{y}")
    x, y = solve_part2(text)
    print(f"Part 2: {x},{y}")


if __name__ == "__main__":
    main()
