use std::{fs};

pub fn main() {
    let file = fs::read_to_string("input/01/input.txt").expect("Should have been able to read file.");
    let mut numbers: Vec<i32> = file.lines().map(|line| line.parse::<i32>().unwrap()).collect();
    numbers.sort();
    let mut chunked: Vec<(i32, usize)> = numbers.chunk_by(|a, b| a == b)
                         .map(|chunk| (chunk[0], chunk.len()))
                         .collect();
    
    chunked.sort_by(|(_, count), (_, count2)| count2.cmp(count));
    let part_1: i32 = chunked.iter().take(3).map(|(value, _)| value).product();
    println!("Part 1: {part_1}");
    let part_2: i32 = chunked.iter().rev().take(3).map(|(value, _)| value).product();
    println!("Part 2: {part_2}");
}
