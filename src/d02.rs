use std::{char, fs};
use std::collections::HashSet;

fn instr_to_index(key: &str, instr: &char) -> usize {
    return key.chars().position(|c| c == *instr).unwrap();
}

pub fn main() {
    let key = "roygbv";
    let cycle_size: i32 = key.len().try_into().unwrap();
    let file = fs::read_to_string("input/02/input.txt").expect("Should have been able to read file.");
    let program = file.trim();

    let mut position = 0;
    for instr in program.chars() {
        let minimum = (position+1) % cycle_size;
        let target: i32 =  instr_to_index(key, &instr).try_into().unwrap();
        let move_diff = (target - minimum).rem_euclid(cycle_size) + 1;
        position += move_diff;
    }
    print!("Part 1: {position}\n");

    let uniq: HashSet<char> = program.chars().collect();
    let mut indices: Vec<usize> = uniq.iter().map(|instr| instr_to_index(key, instr)).collect();
    indices.sort();

    let correction = 
        if indices[0] == 0 { 
            if indices.len() == 1 { 0 }
            else { 6 - indices[1] }
        } else {
            6 - indices[0]
    };
    let part2 = program.len() * 6 - correction;
    println!("Part 2: {part2}");

}
