use std::{cmp::{max, min}, fs};
use Condition::{GT, LT};
use Instruction::{Add, Subtract};

#[derive(Clone, Debug)]
enum Condition {
    GT(i64),
    LT(i64)
}

#[derive(Clone, Debug)]
enum Instruction {
    Add(i64, Option<Condition>),
    Subtract(i64, Option<Condition>),
}

fn parse(line: &str) -> Instruction {
    let chunks: Vec<&str> = line.split(" ").collect();
    if chunks[2] == "acc" {
        let condition = if chunks.len() > 5 {
            match chunks[7] {
                "<" => Some(LT(chunks[8].parse().unwrap())),
                ">" => Some(GT(chunks[8].parse().unwrap())),
                _ => panic!("Unexpected condition token")
            }
        } else {None};
        return Add(chunks[4].parse().unwrap(), condition);
    }  else {
        let condition = if chunks.len() > 5 {
            match chunks[7] {
                "<" => Some(LT(chunks[8].parse().unwrap())),
                ">" => Some(GT(chunks[8].parse().unwrap())),
                _ => panic!("Unexpected condition token")
            }
        } else {None};
        return Subtract(chunks[2].parse().unwrap(), condition);
    }
}

fn apply_cond(cond: Option<Condition>, acc: i64) -> bool {
    match cond {
        None => true,
        Some(GT(comp)) => acc > comp,
        Some(LT(comp)) => acc < comp
    }
}

fn execute(instruction: &Instruction, acc: i64) -> i64 {
    match instruction {
        Add(add, cond) if apply_cond(cond.clone(), acc) => add + acc,
        Subtract(start, cond) if apply_cond(cond.clone(), acc) => start - acc,
        _ => acc
    }
}

pub fn main() {
    let file = fs::read_to_string("input/11/input.txt").expect("Should have been able to read file.");
    let instructions: Vec<Instruction> = file.lines().map(parse).collect();
    let mut acc = 2026;
    for instruction in &instructions {
        acc = execute(instruction, acc);
    }

    println!("Part 1: {}", acc);

    let mut ranges: Vec<(i64, i64)> = Vec::new();
    ranges.push((2026, 2026));
    
    for instruction in instructions.iter().rev() {
        let mut resulting_ranges: Vec<(i64, i64)> = Vec::new();

        for (start_inc, end_inc) in ranges {
            match instruction {
                Add(add, None) =>  {
                    resulting_ranges.push((start_inc - add, end_inc - add));
                }
                Subtract(start, None) => {
                    // start_inc = start - start_inc;
                    // end_inc = start - end_inc;
                    resulting_ranges.push((start - end_inc, start - start_inc));
                } 
                Add(add, Some(LT(d))) => {
                    if end_inc >= *d { // Instruction was skipped
                        resulting_ranges.push((max(start_inc, *d), end_inc));
                    } 

                    if start_inc < d + add { // Instruction was triggered
                        resulting_ranges.push((start_inc - add, min(end_inc, d + add - 1) - add)); // don't think we can guarantee the ordering of this one and the previous one
                    }
                }
                Add(add, Some(GT(d))) => {
                    if start_inc <= *d { // Instruction was skipped
                        resulting_ranges.push((start_inc, min(end_inc, *d)));
                    } 

                    if end_inc > d + add { // Instruction was triggered
                        resulting_ranges.push((max(start_inc, d + add + 1) - add, end_inc - add)); // don't think we can guarantee the ordering of this one and the previous one
                    }
                }
                Subtract(start, Some(LT(d))) => {
                    if end_inc >= *d  { // Instruction was skipped
                        resulting_ranges.push((max(start_inc, *d), end_inc));
                    } 

                    if end_inc > start - d { // Instruction was triggered
                        resulting_ranges.push((start - end_inc, start - max(start_inc, start - d + 1))); // don't think we can guarantee the ordering of this one and the previous one
                    }
                }
                Subtract(start, Some(GT(d))) => {
                    if start_inc <= *d { // Instruction was skipped
                        resulting_ranges.push((start_inc, min(end_inc, *d)));
                    } 

                    if start_inc < start - d { // Instruction was triggered
                        resulting_ranges.push((start - min(end_inc, start - d - 1), start - start_inc)); // don't think we can guarantee the ordering of this one and the previous one
                    }
                }
            }
        }
    
        resulting_ranges.sort();

        let mut resulting_ranges2: Vec<(i64, i64)> = Vec::new();
        let (mut left, mut right) = resulting_ranges[0];
        for i in 1..resulting_ranges.len() {
            let (start1, end1) = resulting_ranges[i];
            if start1 <= right + 1 {
                right = max(right, end1);
            } else {
                resulting_ranges2.push((left, right));
                left = start1;
                right = end1;
            }
        }

        resulting_ranges2.push((left, right));
        ranges = resulting_ranges2;
    }

    let part2_ans: i64 = ranges.iter().map(|(l, r)| r - l + 1).sum();
    println!("Part 2: {}", part2_ans);
}
