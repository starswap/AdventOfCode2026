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

pub fn main() {
    let mut points: HashSet<Point> = HashSet::new();
    let file = fs::read_to_string("input/07/input.txt").expect("Should have been able to read file.");

    let mut instructions: Vec<(Point, Instruction)> = file.trim().lines().map(|line| parse(line, &mut points)).collect();
    instructions.sort_by(|(a, _), (b, _)| a.cmp(b));

    let solver = z3::Solver::new();

    let x_vars: HashMap<Point, z3::ast::Real> = points.iter().map(|point| (point.clone(), z3::ast::Real::new_const(point.to_owned() + "x"))).collect(); 
    let y_vars: HashMap<Point, z3::ast::Real> = points.iter().map(|point| (point.clone(), z3::ast::Real::new_const(point.to_owned() + "y"))).collect(); 
    
    for (point, instruction) in instructions {
        match instruction {
            Instruction::Absolute(x, y) => {
                solver.assert_and_track(x_vars[&point].eq(z3::ast::Real::from_int(&z3::ast::Int::from_i64(x as i64))), &z3::ast::Bool::fresh_const(&("x_".to_owned() + &point + " is at " + &x.to_string() + "," + &y.to_string())));
                solver.assert_and_track(y_vars[&point].eq(z3::ast::Real::from_int(&z3::ast::Int::from_i64(y as i64))), &z3::ast::Bool::fresh_const(&("y_".to_owned() + &point + " is at " + &x.to_string() + "," + &y.to_string())));
            }
            Instruction::Relative(dx, dy, relpos) => {
                solver.assert_and_track((&x_vars[&relpos] + (z3::ast::Real::from_int(&z3::ast::Int::from_i64(dx as i64)))).eq(&x_vars[&point]), &z3::ast::Bool::fresh_const(&("x_rel_".to_owned() + &point + " is " + &dx.to_string() + "," + &dy.to_string() + " from " + &relpos)));
                solver.assert_and_track((&y_vars[&relpos] + (z3::ast::Real::from_int(&z3::ast::Int::from_i64(dy as i64)))).eq(&y_vars[&point]), &z3::ast::Bool::fresh_const(&("y_rel_".to_owned() + &point + " is " + &dx.to_string() + "," + &dy.to_string() + " from " + &relpos)));
            }
            Instruction::Between(a, b) => { 
                solver.assert_and_track((((&x_vars[&a]) + (&x_vars[&b]))).eq(&x_vars[&point] * (z3::ast::Real::from_int(&z3::ast::Int::from_i64(2 as i64)))), &z3::ast::Bool::fresh_const(&("between_x_".to_owned() + &point + " is between " + &a + " and " + &b)));
                solver.assert_and_track((((&y_vars[&a]) + (&y_vars[&b]))).eq(&y_vars[&point] * (z3::ast::Real::from_int(&z3::ast::Int::from_i64(2 as i64)))), &z3::ast::Bool::fresh_const(&("between_y_".to_owned() + &point + " is between " + &a + " and " + &b)));
            }
        }
    }

    let target_part1 = "SHOVEL".to_string();
    let target_part2 = "X".to_string();

    let target_vars_part1: Vec<&z3::ast::Real> = vec![&x_vars[&target_part1], &y_vars[&target_part1]];
    let target_vars_part2: Vec<&z3::ast::Real> = vec![&x_vars[&target_part2], &y_vars[&target_part2]];

    for solution in solver.solutions(&target_vars_part1, false) {
        println!("Part 1: {:?}", solution);
    }

    for solution in solver.solutions(&target_vars_part2, false) {
        println!("Part 2: {:?}", solution);
    }

}
