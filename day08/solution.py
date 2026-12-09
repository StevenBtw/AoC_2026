import marimo

__generated_with = "0.26.1"
app = marimo.App(width="medium")


@app.cell
def _():
    import marimo as mo
    from wigglystuff import FormulaDAG, PlaySlider

    return FormulaDAG, PlaySlider, mo


@app.cell
def _(mo):
    mo.md("""
    # Day 8: Word Pass

    Step N appends the N letters starting at position N, reversed. Part 1 grows
    the seed until the password fits; part 2's start is `+10^14`, too far to
    grow to, so the position is walked *backwards* through the steps instead.
    """)


@app.cell
def _(mo):
    # Puzzle input goes in day08/input.txt (gitignored)
    lines = (mo.notebook_dir() / "input.txt").read_text().strip().splitlines()
    lines
    return (lines,)


@app.cell
def _(lines):
    seed = lines[0].split(": ")[1].strip()
    start = int(lines[1].split(": ")[1])
    length = int(lines[2].split(": ")[1])
    (seed, start, length)
    return length, seed, start


@app.cell
def _():
    import math

    # Length of the string after N extension steps (step N appends N letters)
    def length_after(seed_len, n):
        return seed_len + n * (n + 1) // 2

    # Grow the string step by step, used for part 1 and the visuals
    def extend(seed, steps):
        s = list(seed)
        for n in range(1, steps + 1):
            s.extend(reversed(s[n - 1 : n - 1 + n]))
        return "".join(s)

    # Smallest step N whose resulting string reaches 1-indexed position P
    def step_reaching(seed_len, P):
        n = (math.isqrt(8 * (P - seed_len) + 1) - 1) // 2
        while length_after(seed_len, n) < P:
            n += 1
        return n

    # Char at 1-indexed position P without building the string: a char appended
    # at step N equals the char at 2N - P + L(N-1) in the previous string, so
    # hop backwards until P lands inside the seed
    def char_at(seed, P):
        while P > len(seed):
            n = step_reaching(len(seed), P)
            P = 2 * n - P + length_after(len(seed), n - 1)
        return seed[P - 1]

    def password(seed, start, length):
        return "".join(char_at(seed, start + i) for i in range(length))

    # Full backwards chain for one position, for the part 2 visuals
    def chain(seed, P):
        hops = []
        while P > len(seed):
            n = step_reaching(len(seed), P)
            P_next = 2 * n - P + length_after(len(seed), n - 1)
            hops.append({"step": n, "P before": P, "P after": P_next})
            P = P_next
        return hops

    return chain, extend, length_after, password, step_reaching


@app.cell
def _(mo, password):
    # Both puzzle examples: abcde @ 60 -> dceacbed, abcde @ 10^14+60 -> edebcaac
    assert password("abcde", 60, 8) == "dceacbed"
    assert password("abcde", 100000000000060, 8) == "edebcaac"
    mo.md("Examples check out: `dceacbed` and `edebcaac`")


@app.cell
def _(mo):
    mo.md("""
    ## Part 1: grow the string

    Press play (or drag) to watch each step append its reversed slice.
    """)


@app.cell
def _(PlaySlider, length, mo, seed, start, step_reaching):
    max_steps = step_reaching(len(seed), start + length - 1)
    play = mo.ui.anywidget(
        PlaySlider(value=max_steps, min_value=1, max_value=max_steps, step=1, interval_ms=120, loop=True)
    )
    play
    return max_steps, play


@app.cell
def _(extend, length, length_after, max_steps, mo, play, seed, start):
    import matplotlib.pyplot as plt

    raw = play.value
    n = int(raw["value"] if isinstance(raw, dict) else raw)
    s = extend(seed, n)
    prev_len = length_after(len(seed), n - 1)
    head, chunk = s[:prev_len], s[prev_len:]

    growth_fig, ax = plt.subplots(figsize=(7, 3.5))
    ns = list(range(max_steps + 1))
    ax.plot(ns, [length_after(len(seed), k) for k in ns], "o-", ms=3, label="string length")
    ax.axhline(start + length - 1, color="red", ls="--", lw=1, label="password end")
    ax.plot(n, length_after(len(seed), n), "o", ms=10, color="orange")
    ax.set_xlabel("step")
    ax.set_ylabel("length")
    ax.legend()

    mo.vstack([
        mo.md(f"Step {n}: length {len(s)}, appended slice in bold"),
        mo.md(f"`{head}`**`{chunk}`**"),
        mo.mpl.interactive(growth_fig),
    ])


@app.cell
def _(extend, length, max_steps, mo, seed, start):
    full = extend(seed, max_steps)
    start_slider = mo.ui.slider(
        len(seed), len(full) - length, value=start, show_value=True, label="password start"
    )
    start_slider
    return full, start_slider


@app.cell
def _(full, length, mo, start_slider):
    pw = full[start_slider.value - 1 : start_slider.value - 1 + length]
    mo.md(f"Password at start {start_slider.value}: **`{pw}`**")
    return (pw,)


@app.cell
def _(mo, pw):
    mo.md(f"## Part 1 answer: `{pw}`")


@app.cell
def _(mo):
    mo.md("""
    ## Part 2: backwards reasoning

    trying out something I saw recently: https://www.youtube.com/watch?v=i0VifwD7YGo
    """)


@app.cell
def _(FormulaDAG, chain, length_after, mo, seed, start, step_reaching):
    dag = mo.ui.anywidget(
        FormulaDAG(
            {
                "P": {
                    "tex": r"P = \tangle{start} + 10^{14}",
                    "fn": lambda start: start + 100_000_000_000_000,
                    "label": "the spot in the long string we look at",
                },
                "seedlen": {
                    "tex": r"L_0 = \note{seedlen}{\tangle{L0}}",
                    "fn": lambda L0: int(L0),
                    "label": "how many letters the seed has",
                },
                "N": {
                    "tex": r"N = \left\lceil \frac{\sqrt{8(\use{P} - \use{seedlen}) + 1} - 1}{2} \right\rceil",
                    "fn": lambda P, seedlen: step_reaching(int(seedlen), int(P)),
                    "label": "which step added the letter at that spot",
                },
                "L_before": {
                    "tex": r"L_{before} = \use{seedlen} + \frac{(\use{N} - 1)\,\use{N}}{2}",
                    "fn": lambda seedlen, N: length_after(int(seedlen), int(N) - 1),
                    "label": "string length before that step",
                },
                "P_after": {
                    "tex": r"P_{after} = 2\use{N} - \use{P} + \use{L_before}",
                    "fn": lambda N, P, L_before: 2 * int(N) - int(P) + int(L_before),
                    "label": "the same letter's spot one step earlier",
                },
                "hops": {
                    "tex": r"h = \text{hops until } P \le \use{seedlen}",
                    "fn": lambda P, seedlen: len(chain(seed[: int(seedlen)], int(P))),
                    "label": "hops until we land inside the seed",
                },
            },
            parameters={
                "start": {"value": start, "min_value": 8, "max_value": 3000, "step": 1, "digits": 0, "label": "password start"},
                "L0": {"value": len(seed), "min_value": 1, "max_value": 20, "step": 1, "digits": 0, "label": "seed length"},
            },
            notes={"seedlen": "letters in the seed"},
        )
    )
    dag
    return (dag,)


@app.cell
def _(dag, length, mo, password, seed):
    v = dag.outputs
    P = int(v["P"])
    mo.md(
        f"Target `P = {P:,}`: first hop step `N = {int(v['N']):,}`, "
        f"`P_after = {int(v['P_after']):,}`, collapses in `{int(v['hops'])}` hops. "
        f"Password there: **`{password(seed, P, length)}`**"
    )


@app.cell
def _(chain, mo, seed, start):
    target = start + 100_000_000_000_000
    hops = chain(seed, target)
    hop_slider = mo.ui.slider(0, len(hops), value=len(hops), show_value=True, label="hop")
    mo.vstack([mo.md(f"Target position `{target:,}` collapses in **{len(hops)} hops**"), hop_slider])
    return hop_slider, hops, target


@app.cell
def _(hop_slider, hops, mo, seed):
    import matplotlib.pyplot as plt2

    ps = [h["P before"] for h in hops] + [hops[-1]["P after"]]
    hop_fig, ax2 = plt2.subplots(figsize=(7, 3.5))
    ax2.semilogy(range(len(ps)), ps, "o-", ms=4)
    ax2.axhline(len(seed), color="green", ls="--", lw=1, label="seed length")
    ax2.plot(hop_slider.value, ps[hop_slider.value], "o", ms=12, color="orange")
    ax2.set_xlabel("hop")
    ax2.set_ylabel("position (log scale)")
    ax2.legend()

    h = hops[min(hop_slider.value, len(hops) - 1)]
    mo.vstack([
        mo.md(f"Hop {hop_slider.value}: step {h['step']:,} maps {h['P before']:,} → {h['P after']:,}"),
        mo.mpl.interactive(hop_fig),
    ])


@app.cell
def _(chain, length, mo, seed, target):
    rows = [
        {"password index": i, "position": target + i, "hops": len(chain(seed, target + i))}
        for i in range(length)
    ]
    mo.ui.table(rows)


@app.cell
def _(length, mo, password, seed, target):
    part2 = password(seed, target, length)
    mo.md(f"## Part 2 answer: `{part2}`")


if __name__ == "__main__":
    app.run()
