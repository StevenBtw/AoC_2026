"""Advent of Code 2026 - Day 6: Grafeo (graph database).

Instruction, run from root of repo:

    uv run day06/loader.py

Reads day06/input.txt (gitignored obviously) and writes day06/load.gql
with the INSERT statements to load the light wiring into Grafeo.
"""


from pathlib import Path

# Input and output files
INPUT_FILE = Path(__file__).with_name("input.txt")
OUTPUT_FILE = Path(__file__).with_name("load.gql")


# Parse wiring lines like "1-2,3,4" into nodes and undirected edges
def parse_wiring(input_file: Path) -> tuple[set[int], set[tuple[int, int]]]:
    nodes: set[int] = set()
    edges: set[tuple[int, int]] = set()

    with open(input_file, "r") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue

            src_str, targets_str = line.split("-")
            src = int(src_str)
            nodes.add(src)

            for tgt_str in targets_str.split(","):
                tgt = int(tgt_str)
                nodes.add(tgt)
                edges.add(tuple(sorted((src, tgt))))

    return nodes, edges


# Build the INSERT statement
def build_insert(nodes: set[int], edges: set[tuple[int, int]]) -> str:
    node_lines = [
        f"  (n{nid}:Light {{id: {nid}}})"
        for nid in sorted(nodes)
    ]

    edge_lines = [
        f"  (n{u})-[:WIRE]->(n{v})"
        for u, v in sorted(edges)
    ]

    return "INSERT\n" + ",\n".join(node_lines + edge_lines) + ";\n"


def main() -> None:
    if not INPUT_FILE.exists():
        raise SystemExit(f"Puzzle input not found: {INPUT_FILE} (gitignored)")

    nodes, edges = parse_wiring(INPUT_FILE)

    with open(OUTPUT_FILE, "w") as out:
        out.write(build_insert(nodes, edges))

    print(f"Generated {OUTPUT_FILE} with {len(nodes)} nodes and {len(edges)} edges.")


if __name__ == "__main__":
    main()
