"""Advent of Code 2026 - Day 2: SQL (DuckDB).

Instruction, run for root of repo:

    uv run day02/solution.py

Puzzle input goes in day02/input.txt (gitignored obviously).
"""

from pathlib import Path
import duckdb

# Load data and some preprocessing
INPUT_FILE = Path(__file__).with_name("input.txt")
LOAD_SQL = """
CREATE TABLE instrs AS
SELECT
    row_number() OVER () AS step,
    strpos('roygbv', c) - 1 AS color
FROM (
    SELECT unnest(string_split(trim(content, chr(10) || chr(13) || ' '), '')) AS c
    FROM read_text(?)
)
WHERE c <> ''
"""

# Part 1 solution after cleanup 
PART1_SQL = """
CREATE MACRO step_dist(cur, nxt) AS ((nxt - cur + 5) % 6) + 1;

WITH steps AS (
    SELECT step_dist(lag(color, 1, 0) OVER (ORDER BY step), color) AS dist
    FROM instrs
)
SELECT sum(dist) AS answer
FROM steps;
"""

# Part 2 solution with using key and recursive cte, a bit faster then last year...
PART2_SQL = """
WITH RECURSIVE walk(k, rem, cur, cnts, total) USING KEY (k) AS (
    SELECT
        1 AS k,
        count(*)::INT AS rem,
        0 AS cur,
        [
            count(*) FILTER (WHERE color = 0)::INT,
            count(*) FILTER (WHERE color = 1)::INT,
            count(*) FILTER (WHERE color = 2)::INT,
            count(*) FILTER (WHERE color = 3)::INT,
            count(*) FILTER (WHERE color = 4)::INT,
            count(*) FILTER (WHERE color = 5)::INT
        ] AS cnts,
        0::BIGINT AS total
    FROM instrs
    UNION
    SELECT
        w.k,
        w.rem - 1,
        best.c,
        [w.cnts[i + 1] - (i = best.c)::INT FOR i IN range(6)],
        w.total + best.dist
    FROM walk AS w
    CROSS JOIN LATERAL (
        SELECT i AS c, step_dist(w.cur, i) AS dist
        FROM unnest(range(6)) AS t(i)
        WHERE w.cnts[i + 1] > 0
        ORDER BY dist DESC
        LIMIT 1
    ) AS best
    WHERE w.rem > 0
)
SELECT total AS answer
FROM walk
"""

def main() -> None:
    if not INPUT_FILE.exists():
        raise SystemExit(f"Puzzle input not found: {INPUT_FILE} (gitignored)")

    con = duckdb.connect()  # in-memory
    con.execute(LOAD_SQL, [str(INPUT_FILE)])

    for label, sql in (("Part 1", PART1_SQL), ("Part 2", PART2_SQL)):
        answer = con.execute(sql).fetchone()[0]
        print(f"{label}: {answer}")


if __name__ == "__main__":
    main()