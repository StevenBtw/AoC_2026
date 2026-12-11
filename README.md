# Advent of Code 2026

A different tool (software, language, or package) for each day.

## Bingo Card

One pick per day, pick wisely.
<!-- 12 picks, matching 2025's 12 days. TODO: if AoC 2026 has more days than picks, add picks or a rule for extra days -->

| ~~[TI-84 Plus](day05/)~~ | ~~[Excel (formulas)](day01/)~~ | ~~[SQL (DuckDB)](day02/)~~ | ~~[CUDA (C++)](day12/)~~|
|-----------------------|------------|-----------------|---------------|
| **~~[WebGPU (TypeScript)](day10/)~~** | **~~[Lean 4](day04/)~~** | **~~[GPUI (Rust)](day11/)~~** | **~~[Ascent (Rust)](day03/)~~** |
| **~~[Marimo (Python)](day08/)~~** | **~~[solvOR (Python)](day09/)~~** | **~~[Grafeo (ecosystem)](day06/)~~** | **~~[scikit-learn (Python)](day07/)~~** |

---

### Rules

- Pick a new pick each day, and once picked, it cannot be used again.
- Once a pick is locked in, it cannot be changed anymore, even if part 2 doesn't suit the pick.
- No AI autocomplete allowed, with the exception of generating markup.
- Maximize learning and fun, speed is not relevant.

---

### Languages used

![Languages used](images/langs_dark.svg#gh-dark-mode-only)
![Languages used](images/langs_light.svg#gh-light-mode-only)

## Log

| Day | Tool | Rationale/Experience | Rating | Minutes |
|-----|------|----------------------|--------|---------|
| [1](day01/)  | Excel | Seems easy enough, input too large to type into a calculator by hand. | 0/10 | 1/2 |
| [2](day02/)  | DuckDB | Flashbacks to last year, was fully expecting the need for recursive CTE for part 2, which I learned about last year. | 3/10 | 4/6 |
| [3](day03/)  | Ascent | Hoping later days will have more visually interesting puzzles/solutions, otherwise this pick was a waste, but this was easy with ascent. And quite intuitive for me at least.  | 3/10 | 16/24|
| [4](day04/)  | Lean 4 | Lean 4 on day 4, who needs proof for that? Fun pick, and good documentation! Good timing also since lean proofs are now everywhere only weeks after picking it for my bingocard. | 5/10 | 20/32 |
| [5](day05/)  | TI-84 Plus | Managed to make part 1 work after a lot of trial and error. Part 2 was all about working around the memory limits and rounding limitations of the TI-84. Pain... | 11/10 | >4h/>19h |
| [6](day06/)  | Grafeo ([ide.grafeo.dev](https://ide.grafeo.dev)) | Lights and wires are a graph (I mean, everything is a graph), so a graph database it is. A small Python script turns the input into a `.gql` file I can just import, the rest is shortest-path queries in the browser. | 4/10 | 14/26 |
| [7](day07/)  | sklearn | Part 1 was a breeze, part 2 got me confused, originally looking for visual clues, rereading the question a few times, but in the end it was simpler than I thought. Really like this one! | 6/10 | 36/88 |
| [8](day08/)  | Marimo | Had a lot of fun playing around with Marimo again, definitely overengineerd it for part 2. | 4/10 | 43/119 |
| [9](day09/)  | solvOR | Discovered a flaw in solvOR's `solve_sat` so I had to release a fixed version first. In the end it solvor'ed all my optimization needs. | 7/10 | 68/100 |
| [10](day10/) | WebGPU | Made a little game my daughter can play to solve part 1 for me. AI is normally not allowed, but I make an exception for Alix Intelligence this year. | 5/10 | 52/ |
| [11](day11/) | GPUI | Learned the most from this pick so far, not sure if I will use GPUI in a real project yet, but had fun finding a visual way solve part 1. A few hours in part 2, it looks pretty but my number is still off, actually struggling a bit. | 8/10 | 136 |
| [12](day12/) | CUDA | | | |

---

## Picks

<details>
<summary><strong>Why did I pick these tools?</strong></summary>

- **TI-84 Plus:** actual hardware this time (unlike the Neural Compute Stick last year). The plan was no programming, just the calculator's own interface and built-in functions, but a puzzle that needs loops doesn't fit on the home screen, so it became TI-BASIC typed in on the calculator itself.

- **CUDA (C++):** day 10 last year was the most fun of the run, want another excuse to write a real kernel.

- **solvOR (Python):** the solver pick is back, CP-SAT when the day fits, even if brute force would have been easier.

- **Ascent (Rust):** ascent is a logic programming language (similar to Datalog) embedded in Rust via macros. Could be fun to see how little lines are needed for a harder puzzle.

- **Grafeo (ecosystem):** one pick for the whole Grafeo family, so I can choose whatever fits the day: the Rust engine itself, grafeo-web in the browser, grafeo-cuda, the server, etc. Or maybe even use all four on the same puzzle and show the differences.

- **Marimo (Python):** notebooks are back, plan is to start each day with some EDA, like I said in last year's retrospective.

- **Excel (formulas):** pure formulas, no macros, want to tick the box again on a fitting day.

- **SQL (DuckDB):** SQL can JOIN this year too.

- **WebGPU (TypeScript):** browser-held puzzle state plus GPU compute, with a runnable demo/visualization page.

- **GPUI (Rust):** Zed's GPU-accelerated UI framework, want to build a small interactive desktop app for a day that needs a real GUI with user input.

- **Lean 4:** theorem prover that's also a real functional language, want to solve a day with it and maybe prove something about the solution while I'm at it.

- **scikit-learn (Python):** one shoehorn day in the spirit of 2025's OpenVINO day, using the sklearn toolbox to classify, cluster or regress my way through the puzzle. Locked in even if part 2 hates it.

</details>

## Highlights

<details>
<summary><strong>(contains spoilers!)</strong></summary>

### [Day 5: TI-84 Plus](day05/)

Part 1 runs on the calculator itself as `prgmAOC5`, and it took a lot of trial and error. Wrong answers along the way: 23194 and 19866, before 19872 was accepted.

<p>
<img src="day05/part1_attempts.jpg" alt="prgmAOC5 runs showing the wrong answers 23194 and 19866" height="280">
<img src="day05/part1.jpg" alt="TI-84 Plus running prgmAOC5, part 1 answer 19872" height="280">
</p>

Part 2 caps the screen at four digits, so every reachable value lies between 0 and 9999. Keeping track of 10,000 visited values is the hard part: a TI-84 list holds at most 999 entries.

`prgmAOC5P2` running, half an hour in, fingers crossed:

<img src="day05/part2_running.jpg" alt="TI-84 Plus still running prgmAOC5P2, busy indicator in the corner" height="280">

Each of the 834 list entries packs 12 values as digits (0 not seen, 1 found, 2 done), which covers all 10,000 values in under 999 entries.

In the end, the fix was one character and it cost me a Saturday of walking around with a notebook and a calculator (high school flashbacks). The skip check was `If L₁(A)≠222222222222`, and it became `If L₁(A) and L₁(A)-222222222222`. Comparisons on the TI-84 apparently round to 10 digits, so a 12-digit number one off from 222222222222 still counted as equal. Subtraction keeps the full precision, and any nonzero result counts as true.

<img src="day05/part2.jpg" alt="TI-84 Plus after prgmAOC5P2: running totals settling at 3811539, then Done" height="280">

### [Day 6: Grafeo](day06/)

The full instruction manual goes into [ide.grafeo.dev](https://ide.grafeo.dev) as one generated .gql file.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="day06/ide_load_dark.png">
  <img src="day06/ide_load_light.png" alt="Grafeo IDE after importing load.gql: 1,681 Light nodes and 3,280 WIRE relationships in the graph view">
</picture>

The corners are the lights with the fewest wires; the center is the one light exactly 40 wires away from all four of them.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="day06/ide_query_dark.png">
  <img src="day06/ide_query_light.png" alt="Grafeo IDE running the center query, result: center_light_id 770">
</picture>

### [Day 7: scikit-learn](day07/)

Part 2 turns every instruction into a linear equation: `DictVectorizer` builds the matrix and least squares solves the whole system in one go. Plotted, the locations form two clusters, with the shovel in one and X in the other.

<img src="day07/locations.png" alt="Scatter plot of the solved locations: two clusters, SHOVEL at (10976, 14391), X at (14912, 13324)">

### [Day 8: Marimo](day08/)

Part 2's start is far too many letters to grow the string to, so the position is walked backwards through all the steps instead. A `FormulaDAG` widget from wigglystuff shows the formulas and how each one feeds the next, with live values for my input.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="day08/formulas_dark.png">
  <img src="day08/formulas_light.png" alt="Marimo notebook, part 2: a graph of formulas from P and the seed length L0, through step N and L_before, to P_after, with their values and the password at the bottom">
</picture>

### [Day 10: WebGPU](day10/)

Part 1 became a small browser game, Icy Expanse: load your map, then drag each robot to a shelter. A robot only locks in when it takes a shortest route, and the move counter shows how close you are to the least possible total. Rendering is WebGPU, one instanced quad per tile. Try it yourself at [steven.games](https://steven.games).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="day10/part1_dark.png">
  <img src="day10/part1_light.png" alt="Icy Expanse, map 3 of 5: twelve robot mazes in a row, 8 of 12 robots safe in their shelters with their routes in green">
</picture>

</details>

## Quickstart

<details>
<summary><strong>How to run the solutions yourself</strong></summary>

Each day lives in its own `dayNN/` folder with the puzzle input in `input.txt` (gitignored).

### Requirements
- Python 3.15+
- [uv](https://docs.astral.sh/uv/) for dependency management (covers the Python picks: solvOR, Marimo, SQL/DuckDB, scikit-learn)
- Node.js 22.12+ and a browser with WebGPU (WebGPU day only)
- CUDA 13.x and MSVC (CUDA day only; my setup is an RTX 4090, so the build targets `-arch=sm_89`, change it for other GPUs)
- Rust toolchain (GPUI and Ascent days)
- [elan](https://github.com/leanprover/elan) for the Lean 4 toolchain (Lean day only)

### Setup
```bash
git clone https://github.com/StevenBtw/AoC_2026.git
cd AoC_2026
uv sync
```

### Run a solution

All commands run from the repo root unless they `cd` first.

```bash
# Day 1: Excel, open day01/day1.xlsx

# Day 2: DuckDB, both parts
uv run day02/solution.py

# Day 3: Ascent, input goes in day03/src/input.txt (compiled in with include_str!)
cd day03 && cargo run --release --bin p1 && cargo run --release --bin p2 && cd ..

# Day 4: Lean 4, input read from stdin
cd day04 && lake build && lake exe p1 < input.txt && lake exe p2 < input.txt && cd ..

# Day 5: TI-84 Plus, prgmAOC5 and prgmAOC5P2 run on the calculator itself, the TI-BASIC is in day05/part1.md and day05/part2.md

# Day 6: Grafeo, writes day06/load.gql, then import it at ide.grafeo.dev (see day06/README.md)
uv run day06/loader.py

# Day 7: scikit-learn, both parts in the notebook now
uv run --with jupyter jupyter lab day07/part2.ipynb

# Day 8: Marimo, opens the notebook in the browser
uv run marimo edit day08/solution.py

# Day 9: solvOR, both parts
uv run day09/solution.py

# Day 10: WebGPU, opens a Vite dev server, then load day10/input.txt in the page (needs a WebGPU browser)
cd day10 && npm install && npm test && npm run dev && cd ..

# Day 11: GPUI, opens a window, reads day11/input.txt
cd day11 && cargo run --release && cd ..

# Day 12: CUDA, run from a VS x64 Native Tools prompt (or pass -ccbin with the folder of cl.exe)
cd day12 && nvcc -std=c++20 -Xcompiler /Zc:preprocessor -arch=sm_89 -o solution solution.cu && ./solution && cd ..
```

</details>

## Retrospective

<!-- TODO: write after the event -->
