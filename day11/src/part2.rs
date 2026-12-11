// Part 2: walk the program backwards from an item to the ranges that reach it
use std::cmp::Ordering;

use crate::part1::{Instr, Op};
#[cfg(test)]
use crate::part1::parse_program;

/// Part 2, using Kosmeo to layout a graph to visualise the walk-back of the program
pub fn walk_back(program: &[Instr], item: i64) -> Vec<Vec<(i64, i64, Vec<usize>)>> {
    let mut levels = vec![vec![(item, item, vec![])]];
    for ins in program.iter().rev() {
        let mut raw = Vec::new();
        for (p, &(lo, hi, _)) in levels.last().unwrap().iter().enumerate() {
            let (mut a, mut b) = match ins.op {
                Op::Add => (lo - ins.x, hi - ins.x),
                Op::Reflect => (ins.x - hi, ins.x - lo),
            };
            match ins.cond {
                Some((Ordering::Less, y)) => b = b.min(y),
                Some((Ordering::Greater, y)) => a = a.max(y + 1),
                _ => {}
            }
            if a <= b {
                raw.push((a, b, p));
            }   
            if let Some((ord, y)) = ins.cond {
                let (a, b) = match ord {
                    Ordering::Less => (lo.max(y), hi),
                    Ordering::Greater => (lo, hi.min(y)),
                    Ordering::Equal => unreachable!(),
                };
                if a <= b {
                    raw.push((a, b, p));
                }
            }
        }

        raw.sort_unstable_by_key(|&(lo, hi, _)| (lo, hi));
        let mut merged: Vec<(i64, i64, Vec<usize>)> = Vec::new();
        for (lo, hi, p) in raw {
            if let Some(last) = merged.last_mut().filter(|last| lo <= last.1 + 1) {
                last.1 = last.1.max(hi);
                if !last.2.contains(&p) {
                    last.2.push(p);
                }
            } else {
                merged.push((lo, hi, vec![p]));
            }
        }
        levels.push(merged);
    }
    levels
}

/// The walk-back levels as a graph for kosmeo: a node per range, with chains (one parent, one child) folded away.
pub fn graph(levels: &[Vec<(i64, i64, Vec<usize>)>]) -> (Vec<[u32; 2]>, Vec<u16>) {
    let first: Vec<usize> = levels.iter().scan(0, |n, l| Some(std::mem::replace(n, *n + l.len()))).collect();
    let mut children = vec![0; first.last().unwrap() + levels.last().unwrap().len()];
    for (k, level) in levels.iter().enumerate().skip(1) {
        for (_, _, parents) in level {
            parents.iter().for_each(|&p| children[first[k - 1] + p] += 1);
        }
    }
    let (mut node, mut edges, mut depth) = (vec![0u32; children.len()], vec![], vec![]);
    for (k, level) in levels.iter().enumerate() {
        for (j, (_, _, parents)) in level.iter().enumerate() {
            let id = first[k] + j;
            if parents.len() == 1 && children[id] == 1 {
                node[id] = node[first[k - 1] + parents[0]];
            } else {
                node[id] = depth.len() as u32;
                depth.push(k as u16);
                edges.extend(parents.iter().map(|&p| [node[first[k - 1] + p], node[id]]));
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();
    (edges, depth)
}

#[test]
fn example_part2() {
    let program = parse_program(include_str!("../example.txt")).unwrap();
    let levels = walk_back(&program, 2026);
    let locations = levels.last().unwrap();
    assert_eq!(locations.iter().map(|(lo, hi, _)| hi - lo + 1).sum::<i64>(), 40);
    assert_eq!((locations[0].0, locations.last().unwrap().1), (412, 507));
}
