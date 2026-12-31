use std::{cmp::{min}, fs};
use std::{collections::{HashMap, BinaryHeap}};

// Assume we only have connections in the middle of each face.
// Don't assume only one path (like in Day 10).
/* Left, Up, Right, Down */
/* Cost to get: [
     from left side middle to [left, up, right, down].  
     from up side middle to [left, up, right, down].  
     ...
   ] 
*/

type Square = [[usize; 4]; 4];

const INF: usize = 1_000_000_000_000_000_000;

#[derive(Clone, Debug)]
struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>> 
}

const DR: [i64; 4] = [0, -1, 0, 1];
const DC: [i64; 4] = [-1, 0, 1, 0];
const NE: [usize; 4] = [2, 3, 0, 1];

fn path_find(grid: &Vec<Vec<Square>>, r: usize, c: usize, e: usize) -> HashMap<(usize, usize, usize), usize> {
    let mut dist: HashMap<(usize, usize, usize), usize> = HashMap::new();
    let mut q: BinaryHeap<(i64, (usize, usize, usize))> = BinaryHeap::new();
    let h = grid.len();
    q.push((0, (r, c, e)));    
    dist.insert((r, c, e), 0);

    while !q.is_empty() {
        let (d, (r, c, e)) = q.pop().unwrap();
        if ((-1 * d) as usize) != dist[&(r, c, e)] { continue };
    
        for ep in 0..4 {
            if ep == e { continue };
            
            // Go to (r, c, ep) == (nr, nc, ne)
            let nr = ((r as i64) + DR[ep]) as usize;
            let nc = ((c as i64) + DC[ep]) as usize;
            let ne = NE[ep];

            let new_cost = dist[&(r, c, e)] + grid[r][c][e][ep];

            if !dist.contains_key(&(nr, nc, ne)) || new_cost < dist[&(nr, nc, ne)] {
                dist.insert((nr, nc, ne), new_cost); 
                
                if ((r as i64) + DR[ep]) < 0 || nr >= h || ((c as i64) + DC[ep]) < 0 || nc >= h { // Outside grid
                    // Normally we express the right edge of tile [r][c] as the left edge of tile [r][c+1] if travelling left to right
                    // But in this case we are at the edge of the grid, so we need to represent it with the tiles we do have
                    // in order to be able to use the distance to get the final answer
                    if !dist.contains_key(&(r, c, ep)) || new_cost < dist[&(r, c, ep)] {
                        dist.insert((r, c, ep), new_cost);
                    }
                } else {
                    q.push(((-1 * (dist[&(nr, nc, ne)] as i64)), (nr, nc, ne)));                
                }
            }
        }
    }

    return dist;
}

fn collapse(grid: &Vec<Vec<Square>>) -> Square {
    let h = grid.len();
    let targets = [(h/2, 0, 0), (0, h/2, 1), (h/2, h-1, 2), (h-1, h/2, 3)];
    
    targets.map(|(start_r, start_c, start_e)| {
        let distances = path_find(grid, start_r, start_c, start_e);
        targets.map(|(end_r, end_c, end_e)| 
            {min(INF, *distances.get(&(end_r, end_c, end_e)).unwrap_or_else(|| &INF))})
    })
}

fn expand(room: &Room, rooms: &HashMap<char, Square>) -> Vec<Vec<Square>> {
    room.recursive.iter().map(|row| row.iter().map(|c| rooms[c]).collect()).collect()
}

pub fn main() {
    let file = fs::read_to_string("input/12/input.txt").expect("Should have been able to read file.");

    let rooms: Vec<Room> = file.trim().split("\n\n\n").map(|room_def| {
        let blocks: Vec<&str> = room_def.split("\n\n").collect();
        let (_, r) = blocks[0].split_once(" \"").unwrap();
        Room {
            name: r.chars().nth(0).unwrap(),
            recursive: blocks[1].split("\n").map(|row| row.chars().collect()).collect(),
            mundane: blocks[2].split("\n").map(|row| row.chars().collect()).collect(),
        }
    }).collect();

    let mut levels: Vec<HashMap<char, Square>> = vec![
        rooms.iter().map(|room| {
            let expanded: Vec<Vec<Square>> = room.mundane.iter().map(|row| {
                row.iter().map(|ch| match ch {
                    '#' => [[0, INF, INF, INF], [INF, 0, INF, INF], [INF, INF, 0, INF], [INF, INF, INF, 0]],
                    '.' => [[0, 1, 1, 1], [1, 0, 1, 1], [1, 1, 0, 1], [1, 1, 1, 0]],
                    _   => panic!("Unexpected character {ch} in mundane mode.")
                }).collect()
            }).collect();

            (room.name, collapse(&expanded))
        }).collect()
    ];

    for _ in 0..9 {
        let next_level = rooms.iter().map(|room| {
                let expanded = expand(room, &levels.last().unwrap());
                let collapsed = collapse(&expanded);
                (room.name, collapsed)
        }).collect();
        levels.push(next_level);
    }

    println!("Part 1: {}", levels.last().unwrap()[&'T'][0][2] - 1);
    println!("Part 2: *");

}
