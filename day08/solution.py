import marimo

__generated_with = "0.26.1"
app = marimo.App()


@app.cell
def _():
    import marimo as mo

    return (mo,)


@app.cell
def _(mo):
    mo.md("""
    # Day 8: Marimo
    """)
    return


@app.cell
def _(mo):
    # Puzzle input goes in day08/input.txt (gitignored)
    lines = (mo.notebook_dir() / "input.txt").read_text().strip().splitlines()
    mo.md(f"{len(lines)} lines, first: `{lines[0]}`")
    return (lines,)


@app.cell
def _(mo):
    mo.md("""
    ## EDA
    """)
    return


@app.cell
def _(lines):
    lines
    return


@app.cell
def _(mo):
    mo.md("""
    Parse the seed, password start, and password length from the input.
    """)
    return


@app.cell
def _(lines):
    seed = lines[0].split(": ")[1].strip()
    password_start = int(lines[1].split(": ")[1].strip())
    password_length = int(lines[2].split(": ")[1].strip())
    (seed, password_start, password_length)
    return (password_length, password_start, seed)


@app.cell
def _(mo):
    mo.md("""
    ## The extension algorithm

    On each step N (starting at N=1), take the N letters starting from the
    Nth letter (1-indexed), reverse them, and append to the end of the string.
    Repeat until the string is long enough to contain the password.
    """)
    return


@app.cell
def _(mo):
    mo.md("""
    Verify the algorithm against the puzzle example:
    seed `abcde`, start 60, length 8 should give `dceacbed`.
    """)
    return


@app.cell
def _():
    def extend(s, needed_length):
        s = list(s)
        step = 1
        while len(s) < needed_length:
            chunk = s[step - 1 : step - 1 + step]  # N letters starting at position N (1-indexed)
            s.extend(reversed(chunk))
            step += 1
        return "".join(s), step - 1

    example, example_steps = extend("abcde", 60 + 8 - 1)
    example_password = example[60 - 1 : 60 - 1 + 8]
    mo.md(f"Example after {example_steps} steps: `{example}`<br>Password: `{example_password}`")
    return (extend,)


@app.cell
def _(mo):
    mo.md("""
    ## Part 1
    """)
    return


@app.cell
def _(extend, password_length, password_start, seed):
    full, steps = extend(seed, password_start + password_length - 1)
    part1 = full[password_start - 1 : password_start - 1 + password_length]
    mo.md(f"Seed `{seed}` extended over {steps} steps to length {len(full)}.<br>**Password: `{part1}`**")
    return (full, part1, steps)


@app.cell
def _(mo):
    mo.md("""
    ## Part 2
    """)
    return


@app.cell
def _():
    part2 = None
    part2
    return


if __name__ == "__main__":
    app.run()
