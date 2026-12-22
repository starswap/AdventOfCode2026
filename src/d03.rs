use std::{char, fs};
use std::cmp::min;

const TREE: char = '#';

pub fn main() {
    let file = fs::read_to_string("input/03/input.txt").expect("Should have been able to read file.");
    let is_tree: Vec<Vec<bool>> = file.trim().lines().map(|line| line.chars().map(|ch| ch == TREE).collect()).collect();
    let h = is_tree.len();
    let w = is_tree.first().unwrap().len();

    let mut count = 0;
    let mut trees: Vec<(usize, usize)> = Vec::new();
    for y1 in 0..h {
        for x1 in 0..w {
            if is_tree[y1][x1] {
                trees.push((y1.try_into().unwrap(), x1.try_into().unwrap()));
            }

            for d in 1..(min(h - y1, w - x1)) {
                if is_tree[y1][x1] && is_tree[y1 + d][x1] && is_tree[y1][x1 + d] && is_tree[y1 + d][x1 + d] {
                    count += 1;
                }
            }
        }
    }
    println!("Part 1: {count}");

    count = 0;
    for (y1, x1) in &trees {
        for (y2, x2) in &trees {
            if y1 <= y2 && x1 <= x2 && !((y1 == y2)) {
                let dy = y2 - y1;            
                let dx = x2 - x1;
                
                if dy > *x1 || dy > *x2 {continue;}

                let x3 = x1 - dy;
                let x4 = x2 - dy;

                let y3 = y1 + dx;
                let y4 = y2 + dx;

                let tree3 = is_tree.get(y3).and_then(|r| (*r).get(x3)).filter(|x| **x);
                let tree4 = is_tree.get(y4).and_then(|r| (*r).get(x4)).filter(|x| **x);

                if tree3.and(tree4).is_some() {
                    count += 1;
                }
            }
        }
    }
    println!("Part 2: {count}");

}
