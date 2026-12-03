use ascent::ascent;

ascent! {
    relation tree(isize, isize);
    relation square(isize, isize, isize);
    square(r, c, d) <--
        tree(r, c),
        tree(r, c2),
        let d = c2 - c,
        if d > 0,
        tree(r + d, c),
        tree(r + d, c2);
}

fn main() {
    let input = include_str!("input.txt");
    let mut prog = AscentProgram::default();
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
    prog.run();
    println!("Total squares: {}", prog.square.len());
}