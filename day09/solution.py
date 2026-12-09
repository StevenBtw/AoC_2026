"""Advent of Code 2026 - Day 9: solvOR.

Instruction, run from root of repo:

    uv run day09/solution.py

Puzzle input goes in day09/input.txt (gitignored obviously).
"""

from pathlib import Path

import solvor

INPUT_FILE = Path(__file__).with_name("input.txt")


def part1(lines: list[str]):
    return None


def part2(lines: list[str]):
    return None


if __name__ == "__main__":
    lines = INPUT_FILE.read_text().strip().splitlines()
    print("Part 1:", part1(lines))
    print("Part 2:", part2(lines))
