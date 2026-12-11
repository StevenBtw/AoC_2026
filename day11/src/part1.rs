// Part 1: parse the accumulator program and run it forwards
use std::{cmp::Ordering, rc::Rc};

pub enum Op {
    Add,     // acc = acc + x
    Reflect, // acc = x - acc
}

pub struct Instr {
    pub op: Op,
    pub x: i64,
    pub cond: Option<(Ordering, i64)>,
    pub text: String,
}

impl Instr {
    fn parse(line: &str) -> Option<Self> {
        let t: Vec<&str> = line.split_whitespace().collect();
        let num = |i: usize| t.get(i)?.parse::<i64>().ok();
        let (op, x) = if *t.get(2)? == "acc" { (Op::Add, num(4)?) } else { (Op::Reflect, num(2)?) };
        let cond = match t.get(7) {
            None => None,
            Some(c) => Some((if *c == "<" { Ordering::Less } else { Ordering::Greater }, num(8)?)),
        };
        Some(Self { op, x, cond, text: line.to_string() })
    }

    pub fn runs(&self, acc: i64) -> bool {
        self.cond.is_none_or(|(ord, y)| acc.cmp(&y) == ord)
    }

    fn apply(&self, acc: i64) -> i64 {
        match self.op {
            _ if !self.runs(acc) => acc,
            Op::Add => acc + self.x,
            Op::Reflect => self.x - acc,
        }
    }
}

pub fn parse_program(text: &str) -> Option<Rc<[Instr]>> {
    text.lines().filter(|l| !l.trim().is_empty()).map(Instr::parse).collect()
}

pub fn run(program: &[Instr], start: i64) -> Rc<[i64]> {
    let mut acc = start;
    std::iter::once(start).chain(program.iter().map(|ins| { acc = ins.apply(acc); acc })).collect()
}

#[test]
fn example() {
    let program = parse_program(include_str!("../example.txt")).unwrap();
    assert_eq!(run(&program, 2026)[program.len()], 3545);
}
