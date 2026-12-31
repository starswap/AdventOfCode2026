use core::panic;
use std::{collections::VecDeque, fs};
use NeighbourPipeState::{Blocked, Unknown, Connect};
use std::collections::HashMap;

#[derive(PartialEq)]
enum NeighbourPipeState {
    Blocked,
    Unknown,
    Connect
}

fn print_time(grid: &Vec<Vec<char>>) -> usize {
    let base_print_time: HashMap<char, usize> = HashMap::from([('.', 0), ('#', 0), ('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]);
    let mut total_time: usize = 0;

    for r in 0..(grid.len()) {
        for c in 0..(grid.first().unwrap().len()) {

            let position_factor = 1 + r + 1000 * c;
            let time = position_factor * base_print_time[&grid[r][c]];
            total_time += time;
        }
    }  
    return total_time;
}

fn dfs(r: usize, c: usize, pr: usize, pc: usize, grid: &Vec<Vec<char>>, seen: &mut Vec<Vec<bool>>) -> bool {
    if grid[r][c] == '.' || grid[r][c] == '#' {
        return true;
    } else if seen[r][c] { // cycle found
        for i in 0..(grid.len()) { // if grid contains any unseen pipe cells we are in trouble.
            for j in 0..(grid.first().unwrap().len()) {
                if grid[i][j] != '#' && !seen[i][j] {
                    return false;
                } 
            }
        }
        return true; // seen all cells so must be one big cycle
    } else {
        seen[r][c] = true;
        let to_try: [(i32, i32); 2] = match grid[r][c] {
            '|' => [(-1, 0), (1, 0)],
            '-' => [(0, -1), (0, 1)],
            'F' => [(1, 0), (0, 1)],
            'L' => [(-1, 0), (0, 1)],
            'J' => [(-1, 0), (0, -1)],
            '7' => [(1, 0), (0, -1)],
            _ => { panic!("Unexpected character found in grid"); }
        };

        let mut ok = true;
        for (dr, dc) in to_try {
            let nr = dr + (r as i32);
            let nc = dc + (c as i32);
            if (nr < 0) || (nr as usize >= grid.len()) || (nc < 0) || (nc as usize >= grid[0].len()) || (nr as usize == pr && nc as usize == pc) {
                continue;
            } else {
                ok &= dfs(nr as usize, nc as usize, r, c, grid, seen);
            }
        }
        return ok;
    }
}

fn dfs2(r: usize, c: usize, pr: usize, pc: usize, grid: &Vec<Vec<char>>, seen: &mut Vec<Vec<bool>>) -> bool {
    if grid[r][c] == '.' || grid[r][c] == '#' {
        return false;
    } else if seen[r][c] { // cycle found
        for i in 0..(grid.len()) { // if grid contains any unseen pipe cells we are in trouble.
            for j in 0..(grid.first().unwrap().len()) {
                if grid[i][j] != '#' && !seen[i][j] {
                    return false;
                } 
            }
        }
        return true; // seen all cells so must be one big cycle.
    } else {
        seen[r][c] = true;
        let to_try: [(i32, i32); 2] = match grid[r][c] {
            '|' => [(-1, 0), (1, 0)],
            '-' => [(0, -1), (0, 1)],
            'F' => [(1, 0), (0, 1)],
            'L' => [(-1, 0), (0, 1)],
            'J' => [(-1, 0), (0, -1)],
            '7' => [(1, 0), (0, -1)],
            _ => { panic!("Unexpected character found in grid"); }
        };

        let mut ok = false;
        for (dr, dc) in to_try {
            let nr = dr + (r as i32);
            let nc = dc + (c as i32);
            if (nr < 0) || (nr as usize >= grid.len()) || (nc < 0) || (nc as usize >= grid[0].len()) || (nr as usize == pr && nc as usize == pc) {
                continue;
            } else {
                ok |= dfs2(nr as usize, nc as usize, r, c, grid, seen);
            }
        }
        return ok;
    }
}


// TODO: Technically we can also prune when we infer as well.
fn can_be_single_loop(grid: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    let mut ok = true;
    // for r in 0..(grid.len()) {
    //     for c in 0..(grid.first().unwrap().len()) {
    if grid[r][c] != '.' && grid[r][c] != '#' {
        let mut seen: Vec<Vec<bool>> = vec![vec![false; grid[0].len()]; grid.len()];
        ok &= dfs(r, c, 1000000000, 100000000, grid, &mut seen);
    }
    //      }
    // }

    return ok;
}

fn is_done(grid: &Vec<Vec<char>>) -> bool {
    for r in 0..(grid.len()) {
        for c in 0..(grid.first().unwrap().len()) {
            if grid[r][c] == '.' {
                return false;
            }
         }
    }

    for r in 0..(grid.len()) {
        for c in 0..(grid.first().unwrap().len()) {
            if grid[r][c] != '#' {
                let mut seen: Vec<Vec<bool>> = vec![vec![false; grid[0].len()]; grid.len()];
                return dfs2(r, c, 1000000000, 100000000, grid, &mut seen);
            }
         }
    }
    return true;
}

fn get_point_possibilities(grid: &Vec<Vec<char>>, r: usize, c: usize, w: usize, h: usize) -> (NeighbourPipeState, NeighbourPipeState, NeighbourPipeState, NeighbourPipeState) {
    let left = if c == 0 || grid[r][c-1] == '#' || grid[r][c-1] == '7' || grid[r][c-1] == 'J' || grid[r][c-1] == '|' { Blocked } else if grid[r][c-1] == '.' { Unknown } else { Connect };  
    let right = if c == w - 1 || grid[r][c+1] == '#' || grid[r][c+1] == 'L' || grid[r][c+1] == 'F' || grid[r][c+1] == '|' { Blocked } else if grid[r][c+1] == '.' { Unknown } else { Connect };  
    let up = if r == 0 || grid[r-1][c] == '#' || grid[r-1][c] == 'L' || grid[r-1][c] == 'J' || grid[r-1][c] == '-' { Blocked } else if grid[r-1][c] == '.' { Unknown } else { Connect };  
    let down = if r == h - 1 || grid[r+1][c] == '#' || grid[r+1][c] == 'F' || grid[r+1][c] == '7' || grid[r+1][c] == '-' { Blocked } else if grid[r+1][c] == '.' { Unknown } else { Connect };  
    return (left, up, right, down);    
}

fn derive_one_step(grid: &mut Vec<Vec<char>>, r: usize, c: usize, w: usize, h: usize) -> bool {
    if grid[r][c] == '.' {
        let new_value = 
            match get_point_possibilities(grid, r, c, w, h) {
                (Connect, _, Connect, _) | (_, Blocked, _, Blocked) => Some('-'),
                (_, Connect, _, Connect) | (Blocked, _, Blocked, _) => Some('|'),
                (Connect, Connect, _, _) | (_, _, Blocked, Blocked) => Some('J'),
                (_, Connect, Connect, _) | (Blocked, _, _, Blocked) => Some('L'),
                (_, _, Connect, Connect) | (Blocked, Blocked, _, _) => Some('F'),
                (Connect, _, _, Connect) | (_, Blocked, Blocked, _) => Some('7'),
                _ => None
            };   
        
        if let Some(new) = new_value {
            grid[r][c] = new;
            return true;
        }
    }
    return false;
}

// recursive derive
fn derive(grid: &mut Vec<Vec<char>>, w: usize, h: usize) {
    let mut changed = true;
    
    while changed {
        changed = false;

        for r in 0..h {
            for c in 0..w {
                if derive_one_step(grid, r, c, w, h) {
                    changed = true;
                }
            }
        }
    }
}

const DR: [i32; 4] = [1, 0, 0, -1];
const DC: [i32; 4] = [0, 1, -1, 0];

fn recursive_derive(grid: &mut Vec<Vec<char>>, w: usize, h: usize, r: usize, c: usize, reset_changes: &mut Vec<(usize, usize, char)>) {
    let old = grid[r][c];
    if derive_one_step(grid, r, c, w, h) {
        reset_changes.push((r, c, old));
        for i in 0..4 {
            let nr: i32 = r as i32 + DR[i];
            let nc: i32 = c as i32 + DC[i];

            if nr >= 0 && nc >= 0 && ((nc as usize) < w) && ((nr as usize) < h) {
                recursive_derive(grid, nr as usize, nc as usize, w, h, reset_changes);
            }
        }
    }
}

fn guess(grid: &mut Vec<Vec<char>>, w: usize, h: usize, r: usize, c: usize, holes: &mut VecDeque<(usize, usize)>) -> bool {
    let (left, up, right, down) = get_point_possibilities(grid, r, c, w, h);
    if left != Blocked && right != Blocked && up != Connect && down != Connect {
        grid[r][c] = '-';
        if part2(grid, w, h, r, c, holes) { return true };
    } 
    if up != Blocked && down != Blocked && left != Connect && right != Connect {
        grid[r][c] = '|';
        if part2(grid, w, h, r, c, holes) { return true };
    }
    if up != Blocked && left != Blocked && right != Connect && down != Connect {
        grid[r][c] = 'J';
        if part2(grid, w, h, r, c, holes) { return true };
    }
    if down != Blocked && left != Blocked && up != Connect && right != Connect {
        grid[r][c] = '7';
        if part2(grid, w, h, r, c, holes) { return true };
    }
    if up != Blocked && right != Blocked && down != Connect && left != Connect {
        grid[r][c] = 'L';
        if part2(grid, w, h, r, c, holes) { return true };
    }
    if down != Blocked && right != Blocked && up != Connect && left != Connect {
        grid[r][c] = 'F';
        if part2(grid, w, h, r, c, holes) { return true };
    }
    return false;
}

fn apply_reset(grid: &mut Vec<Vec<char>>, changes: &Vec<(usize, usize, char)>) {
    for (r, c, old) in changes {
        grid[*r][*c] = *old;
    }
}

fn part2(grid: &mut Vec<Vec<char>>, w: usize, h: usize, r: usize, c: usize, holes: &mut VecDeque<(usize, usize)>) -> bool {
    let mut changes: Vec<(usize, usize, char)> = Vec::new();

    for i in 0..4 {
        let nr: i32 = r as i32 + DR[i];
        let nc: i32 = c as i32 + DC[i];

        if nr >= 0 && nc >= 0 && ((nc as usize) < w) && ((nr as usize) < h) {
            recursive_derive(grid, w, h, r, c, &mut changes);
        }
    }

    if holes.is_empty() && is_done(grid) {
        return true;
    } else if !can_be_single_loop(grid, r, c) { // Prune
                                                // (In theory we can also prune starting on the ones we've set by deriving; that doesn't seem to help a lot)
        apply_reset(grid, &changes);
        return false;
    }
    else {

        let (mut r , mut c) = holes.pop_front().unwrap();
        let mut to_put_back: Vec<(usize, usize)> = Vec::new();
        while !(grid[r][c] == '.') {
            to_put_back.push((r,c));
            (r, c) = holes.pop_front().unwrap();
        }
    
        if guess(grid, w, h, r, c, holes) {
            return true;
        } else {
            apply_reset(grid, &changes);
            grid[r][c] = '.';
            holes.push_front((r, c));
            for (r, c) in to_put_back {
                holes.push_front((r, c));
            }
            return false;
        }
    }
}

pub fn main() {
    let file = fs::read_to_string("input/09/input.txt").expect("Should have been able to read file.");
    let mut grid: Vec<Vec<char>> = file.trim().lines().map(|line| line.chars().collect()).collect();
    let w = grid.first().unwrap().len();
    let h = grid.len();

    derive(&mut grid, w, h);

    println!("Part 1: {}", print_time(&grid));
    // for row in &grid {
    //     println!("{}", row.iter().collect::<String>())
    // }

    let mut holes: VecDeque<(usize, usize)> = VecDeque::new();
    for r in 0..h {
        for c in 0..w {
            if grid[r][c] == '.' {
                holes.push_back((r, c));
            }
        }
    }

    if part2(&mut grid, w, h, 0, 0, &mut holes) {
        println!("Part 2: {}", print_time(&grid));
        for row in grid {
            println!("{}", row.iter().collect::<String>())
        }
    } else {
        println!("Part 2: FAILED");
    }

}
