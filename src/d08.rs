use std::{fs};

// i: 1 indexed i.e. as in question
fn get_char(i: usize, seed_chars: &Vec<char>, triangles: &Vec<usize>)-> char {
    if i <= seed_chars.len() {
        return seed_chars[i - 1];
    } else {
        let mut lo: i64 = -1; // out
        let mut hi: i64 = triangles.len().try_into().unwrap(); // in

        while hi - lo > 1 {
            let mid = (hi + lo) / 2;
            if i <= triangles[mid as usize] {
                hi = mid;
            } else { // i > triangles[mid]
                lo = mid;
            }
        }

        let added_with_n = hi + 1;
        let added_as_mth = (triangles[hi as usize] - i) as i64; 
        let same_as = added_with_n + added_as_mth;

        return get_char(same_as as usize, seed_chars, triangles)
    }
}

pub fn main() {
    let file = fs::read_to_string("input/08/input.txt").expect("Should have been able to read file.");
    let lines: Vec<&str> = file.trim().lines().collect();
    let (_, seed) = lines[0].split_once(" ").unwrap();
    let start: usize = lines[1].split_once(": ").unwrap().1.parse().unwrap();
    let length: usize  = lines[2].split_once(": ").unwrap().1.parse().unwrap();

    let mut chars: Vec<char> = seed.chars().collect();
    let mut n = 1;

    while chars.len() < start + length - 2 {
        for i in ((n - 1)..(2 * n - 1)).rev() {
            chars.push(chars[i]);
        }
        n += 1;
    }

    println!("Part 1: {}", chars[start-1..start+length-1].iter().cloned().collect::<String>());

    let part2_start = 100000000000000 + start; 
    let mut triangles: Vec<usize> = vec![1 + seed.len()];
    let mut m = 1;
    let seed_chars: Vec<char> = seed.chars().collect();

    while *triangles.last().unwrap() < part2_start + length - 2 {
        m += 1;
        triangles.push(m + triangles.last().unwrap());
    }

    print!("Part 2: ");
    for i in part2_start..part2_start + length {
        print!("{}", get_char(i, &seed_chars, &triangles));
    }
    println!("");

}
