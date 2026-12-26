use std::{cmp::max, collections::{HashSet}, fs};


pub fn main() {
    let file = fs::read_to_string("input/06/input.txt").expect("Should have been able to read file.");
    let mut al: Vec<Vec<usize>> = vec![Vec::new(); 2500];

    for line in file.trim().lines() {
        let (l, rs) = line.split_once("-").unwrap();
        for r in rs.split(",") {
            let li = l.parse::<usize>().unwrap() - 1;
            let ri = r.parse::<usize>().unwrap() - 1;
            al[li].push(ri.try_into().unwrap());
            al[ri].push(li.try_into().unwrap());
        }
    }

    let n_sq = al.iter().filter(|vs| !vs.is_empty()).count();
    println!("{n_sq}");
    let n: usize = n_sq.isqrt();
    let mut grid: Vec<Vec<usize>> = vec![vec![0; n]; n];
    let mut seen: HashSet<usize> = HashSet::new();
    let mut corner1: usize = 0;

    for i in 0..n_sq {
        if al[i].len() == 2 {
            corner1 = i;
            break;
        }
    }
    
    let mut r = 0;
    let mut c = 0;
    let mut i = corner1;

    while !(r == n - 1 && c == n - 1 ) {
        grid[r][c] = i;
        seen.insert(i);
        
        // println!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", r, c, i, al[i], seen.contains(&605), seen.contains(&994), seen.contains(&948), seen.contains(&974), seen.contains(&1413));

        let mut options: Vec<&usize> = al[i].iter().filter(|j: &&usize| !seen.contains(*j) && al[**j].iter().filter(|k| !seen.contains(*k)).count() <= 2).collect();
        options.sort_by(|j1, j2| 
            al[**j1].len().cmp(
                &al[**j2].len()
            ));
        
        
        let ni = *options.last().unwrap();

        let at_end = (c == n - 1 && r % 2 == 0) || (c == 0 && r % 2 == 1);
        let nr = if at_end { r + 1 } else { r };
        let nc = if at_end { c } else if r % 2 == 0 {c + 1} else {c - 1};
        
        if i == 0 || i == 1 || i == 2 || i == 2025 {
            println!("{i} {r} {c}")
        }

        r = nr;
        c = nc;
        i = *ni;
   
    }
    grid[r][c] = i;
    seen.insert(i);

    println!("Part 1: {}", grid[n / 2][n / 2] + 1);
    println!("Part 2: Work out manually from location delta of 0, 1, 2 and 2025");


}
