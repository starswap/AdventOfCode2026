use std::{collections::{HashMap, HashSet, VecDeque}, fs};

type Point = String;

#[derive(Debug, Clone)]
enum Position {
    Absolute(i32, i32),
    Relative(i32, i32, Point),
    Between(Point, Point),
    Extra(Point, Point)
}

fn parse(instruction: &str) -> (Point, Position) {
    let parts: Vec<&str> = instruction.split(" ").collect();
    let loc = parts[0].to_string();    
    let position: Position = match parts[2] {
        "at" => {
            let (x, y) = parts[3].split_once(",").unwrap(); 
            Position::Absolute(x.parse().unwrap(), y.parse().unwrap())
        },
        "between" => {
            let a = parts[3];
            let b = parts[5];
            Position::Between(a.to_string(), b.to_string())
        },
        _ => {
            let (dx, dy) = parts[2].split_once(",").unwrap();
            let rel_to = parts[4].to_string();
            Position::Relative(dx.parse().unwrap(), dy.parse().unwrap(), rel_to)
        }
    };
    return (loc, position);
}

fn find(target: Point, positions: &HashMap<Point, Position>, cache: &mut HashMap<Point, (i32, i32)>) -> (i32, i32) {
    if cache.contains_key(&target) {
        cache[&target]
    } else {
        println!("aa {} ", target);
        let (x, y) = match positions[&target].clone() {
            Position::Absolute(x, y) => (x, y),
            Position::Relative(dx, dy, b) => {
                let (x_, y_) = find(b, positions, cache);
                (dx + x_, dy + y_)
            }
            Position::Between(a, b) => {
                let (x_, y_) = find(a, positions, cache);
                let (x__, y__) = find(b, positions, cache);
                ((x_ + x__) / 2, (y_ + y__) / 2)
            }
        };
        cache.insert(target.clone(), (x, y));
        return cache[&target];
    }

}

fn flip(point: Point, pos: Position) -> Option<(Point, Position)> {
    match position {
        Position::Absolute(_, _) => None,
        Position::Between(p1, p2)

    }

}

pub fn main() {
    let file = fs::read_to_string("input/07/input.txt").expect("Should have been able to read file.");
    let positions: Vec<(Point, Position)> = file.trim().lines().map(parse).collect();



    let mut cache: HashMap<Point, (i32, i32)> = HashMap::new();

    let part1 = find("SHOVEL".to_string(), &positions, &mut cache);
    println!("Part 1: {:?}", part1);
    let part2 = find("X".to_string(), &positions, &mut cache);
    println!("Part 2: {:?}", part2);

}
