use ascent::ascent;

ascent! {
    // Input fact: coordinates of each '#' tree
    relation tree(isize, isize);

    // Derived fact: a valid square defined by top-left (r, c) and side length `d`
    relation square(isize, isize, isize);

    square(r, c, d) <--
        tree(r, c),
        tree(r, c + d),
        if *d > 0,
        tree(r + d, c),
        tree(r + d, c + d);
}

fn main() {
    let input = include_str!("input.txt");

    let mut prog = AscentProgram::default();

    // Parse the grid and populate the `tree(row, col)` relation
    prog.tree = input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(c, _)| (r as isize, c as isize))
        })
        .collect();

    // Execute the Datalog fixed-point evaluation
    prog.run();

    println!("Total squares: {}", prog.square.len());
}