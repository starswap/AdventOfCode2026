use std::collections::HashSet;
use std::{char, fs};

const WILDCARD: char = '?';

// for step in range n
//    create n character sets
//    failed = false
//    for i in range n
//        sets[i % step] += barcode[i]
//        if sets[i % step] now contains more than just ? and 1 other then:
//          failed = true
//          break
//    if !failed
//       print(Answer = step)

fn key_length(barcode: &str) -> usize {
    let n = barcode.len();
    let barcode_chars: Vec<char> = barcode.chars().collect();
    let mut sets: Vec<HashSet<char>> = vec![HashSet::new(); n];


    for step in 1..n {
        for set in &mut sets {
            set.clear();
        }

        let mut failed = false;
        for i in 0 .. n {
            sets[i % step].insert(barcode_chars[i]);
            if sets[i % step].len() > 2 || (sets[i % step].len() == 2 && !sets[i % step].contains(&WILDCARD)) {
                failed = true;
                break;
            }
        }

        if !failed {
            return step;
        }
    }
    return n;
}


pub fn main() {
    let file = fs::read_to_string("input/04/input.txt").expect("Should have been able to read file.");
    // let part1: usize = file.trim().lines().map(key_length).sum();
    let size = file.replace("\n", "").len();
    println!("{size}");
    let part2 = key_length(&file.replace("\n", ""));

    // println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
