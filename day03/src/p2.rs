use ascent::ascent;

ascent! {
    relation tree(isize, isize);
    relation square(isize, isize, isize, isize);
    square(r1, c1, dr, dc) <--
        tree(r1, c1),
        tree(r2, c2),
        let dr = r2 - r1,
        let dc = c2 - c1,
        if dr >= 0 && dc > 0,
        tree(r2 + dc, c2 - dr),
        tree(r1 + dc, c1 - dr);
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
    println!("Total squares (including rotated): {}", prog.square.len());
}