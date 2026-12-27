use std::{collections::{HashMap, HashSet}, fs};

type Point = String;

#[derive(Debug, Clone)]
enum Instruction {
    Absolute(i32, i32),
    Relative(i32, i32, Point),
    Between(Point, Point)
}

fn parse(instruction: &str, points: &mut HashSet<Point>) -> (Point, Instruction) {
    let parts: Vec<&str> = instruction.split(" ").collect();
    let loc = parts[0].to_string();
    points.insert(loc.clone());

    let position: Instruction = match parts[2] {
        "at" => {
            let (x, y) = parts[3].split_once(",").unwrap(); 
            Instruction::Absolute(x.parse().unwrap(), y.parse().unwrap())
        },
        "between" => {
            let a = parts[3];
            let b = parts[5];
            points.insert(a.to_string());
            points.insert(b.to_string());
            Instruction::Between(a.to_string(), b.to_string())
        },
        _ => {
            let (dx, dy) = parts[2].split_once(",").unwrap();
            let rel_to = parts[4].to_string();
            points.insert(rel_to.to_string());
            Instruction::Relative(dx.parse().unwrap(), dy.parse().unwrap(), rel_to)
        }
    };
    return (loc, position);
}

// fn find(target: Point, positions: &HashMap<Point, Instruction>, cache: &mut HashMap<Point, (i32, i32)>) -> (i32, i32) {
//     if cache.contains_key(&target) {
//         cache[&target]
//     } else {
//         println!("aa {} ", target);
//         let (x, y) = match positions[&target].clone() {
//             Instruction::Absolute(x, y) => (x, y),
//             Instruction::Relative(dx, dy, b) => {
//                 let (x_, y_) = find(b, positions, cache);
//                 (dx + x_, dy + y_)
//             }
//             Instruction::Between(a, b) => {
//                 let (x_, y_) = find(a, positions, cache);
//                 let (x__, y__) = find(b, positions, cache);
//                 ((x_ + x__) / 2, (y_ + y__) / 2)
//             }
//         };
//         cache.insert(target.clone(), (x, y));
//         return cache[&target];
//     }

// }

pub fn main() {

    let mut points: HashSet<Point> = HashSet::new();

    let file = fs::read_to_string("input/07/input.txt").expect("Should have been able to read file.");
    println!("{}", file.trim().lines().count());

    let instructions: Vec<(Point, Instruction)> = file.trim().lines().map(|line| parse(line, &mut points)).collect();
    // let instructions: HashMap<Point, Instruction> = file.trim().lines().map(|line| parse(line, &mut points)).collect();

    println!("instructions {:?}", instructions);
    // println!("{}", points.len());
    // println!("{}", instructions.len());
    // let mut cache: HashMap<Point, (i32, i32)> = HashMap::new();

    // let part1 = find("SHOVEL".to_string(), &instructions, &mut cache);

    // println!("Part 1: {:?}", part1);


    let solver = z3::Solver::new();

    let x_vars: HashMap<Point, z3::ast::Int> = points.iter().map(|point| (point.clone(), z3::ast::Int::fresh_const(&(point.to_owned() + "x")))).collect(); 
    let y_vars: HashMap<Point, z3::ast::Int> = points.iter().map(|point| (point.clone(), z3::ast::Int::fresh_const(&(point.to_owned() + "y")))).collect(); 
    
    // println!("{:?}", instructions);

    for (point, instruction) in instructions {
        match instruction {
            Instruction::Absolute(x, y) => {
                solver.assert(x_vars[&point].eq(x));
                solver.assert(y_vars[&point].eq(y));
            }
            Instruction::Relative(dx, dy, relpos) => {
                solver.assert((&x_vars[&relpos] + dx).eq(&x_vars[&point]));
                solver.assert((&y_vars[&relpos] + dy).eq(&y_vars[&point]));
            }
            Instruction::Between(a, b) => {
                solver.assert((((&x_vars[&a]) + (&x_vars[&b]))).eq(&x_vars[&point] * 2));
                solver.assert((((&y_vars[&a]) + (&y_vars[&b]))).eq(&y_vars[&point] * 2));
            }
        }
    }

    let target = "SHOVEL".to_string();
    let all_variables: Vec<&z3::ast::Int> = vec![&x_vars[&target], &y_vars[&target]];
    // let all_variables: Vec<&z3::ast::Int> = vec![vec![&x_vars[&target], &y_vars[&target]], x_vars.values().collect::<Vec<&z3::ast::Int>>(), y_vars.values().collect()].concat();
    println!("BUNGLE");
    for solution in solver.solutions(&all_variables, false) {
        println!("Part 2: {:?}", solution);
    }

    // println!("Part 2: {:?}", part2);

}
