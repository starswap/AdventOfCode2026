use std::collections::{BinaryHeap, HashMap};
use std::{fs};
use std::cmp::min;

const DR: [i32; 4] = [0, 0, 1, -1];
const DC: [i32; 4] = [1, -1, 0, 0];

fn dfs(r: usize, c: usize, pr: usize, pc: usize, grid: &Vec<Vec<char>>, w: usize, h: usize, dfs_dist: &mut HashMap<(usize, usize), usize>) -> usize {
     if grid[r][c] == 'S' {
        dfs_dist.insert((r, c), 0);
        return 0;
    } else {

        let mut ans = 1_000_000_000;

        for i in 0..4 {
            let nr = r as i32 + DR[i];
            let nc = c as i32 + DC[i];
            
            if nr >= 0 && nc >= 0 && (nr as usize) < h && (nc as usize) < w && !(pr == (nr as usize) && pc == (nc as usize)) && !(grid[nr as usize][nc as usize] == '#') {
                ans = min(ans, 1 + dfs(nr as usize, nc as usize, r, c, grid, w, h, dfs_dist));
            }
        }
        dfs_dist.insert((r, c), min(*dfs_dist.get(&(r, c)).unwrap_or_else(|| &10000000), ans));
        return ans;
    }
}

// fn heuristic(robots: &Vec<(usize, usize)>, sheds: &Vec<(usize, usize)>) -> i32 {
//     let heur = robots.iter().zip(sheds).map(|((rr, rc), (sr, sc))| rr.abs_diff(*sr) + rc.abs_diff(*sc)).max().unwrap() as i32;
//     return heur;
// }

fn heuristic(robots: &Vec<(usize, usize)>, dfs_dist: &HashMap<(usize, usize), usize>) -> i32 {
    let heur = robots.iter().map(|(r, c)| dfs_dist[&(*r, *c)]).max().unwrap() as i32;
    return heur;
}

pub fn main() {
    let file = fs::read_to_string("input/10/input.txt").expect("Should have been able to read file.");
    let regions = file.split("\n\n");
    let mut part1_ans = 1;
    let mut part2_ans = 1;

    for region in regions {
        let grid: Vec<Vec<char>> = region.lines().map(|row| row.chars().collect()).collect();
        let w = grid[0].len();
        let h = grid.len();
        
        let mut region_total = 0;
        let mut robots: Vec<(usize, usize)> = Vec::new();
        let mut sheds: Vec<(usize, usize)> = Vec::new();

        let mut dfs_dist: HashMap<(usize, usize), usize> = HashMap::new();

        for r in 1..h-1 {
            for c in 1..w-1 {
                if grid[r][c] == '@' {
                    robots.push((r, c));
                    region_total += dfs(r, c, 10000000, 1000000, &grid, w, h, &mut dfs_dist);
                } else if grid[r][c] == 'S' {
                    sheds.push((r, c));
                } else if grid[r][c] != '#' {
                    dfs(r, c, 10000000, 1000000, &grid, w, h, &mut dfs_dist);
                }
            }
        }
        part1_ans *= region_total;

        let mut dist: HashMap<Vec<(usize, usize)>, usize> = HashMap::new(); 
        let mut q: BinaryHeap<(i32, Vec<(usize, usize)>)> = BinaryHeap::new();
        q.push((-1 * heuristic(&robots, &dfs_dist), robots.clone()));
        dist.insert(robots, 0);

        loop {
            let (dist_plus_heur, robots) = q.pop().unwrap();
            
            if dist[&robots] as i32 + heuristic(&robots, &dfs_dist) != -1* dist_plus_heur {
                continue;
            }

            let mut done = false;
            for i in 0..4 {
                let new_robots: Vec<(usize, usize)> = robots.iter().map(|(r, c)| {
                    let nr = ((*r as i32) + DR[i]) as usize;
                    let nc = ((*c as i32) + DC[i]) as usize;
                    return if grid[nr][nc] != '#' {
                        (nr, nc)
                    } else {
                        (*r, *c)
                    };
                }).collect();

                if new_robots == sheds {
                    part2_ans *= dist[&robots] + 1;
                    done = true;
                }

                if !dist.contains_key(&new_robots) || dist[&robots] + 1 < dist[&new_robots]  {
                    dist.insert(new_robots.clone(), dist[&robots] + 1); 
                    q.push((-1 * (heuristic(&new_robots, &dfs_dist) + dist[&new_robots] as i32), new_robots));
                }

            }
            if done {
                break;
            }
        }
    }

    println!("Part 1 {}", part1_ans);
    println!("Part 2 {}", part2_ans);
}
