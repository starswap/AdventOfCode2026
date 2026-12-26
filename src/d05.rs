use std::{collections::{HashSet, VecDeque}, fs};

use crate::d05::Button::{Append, Backspace, Multiply, Octal, Divide, Replace};

#[derive(Debug)]
enum Button {
    Backspace,
    Octal,
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(char, char)
}

fn parse(button_string: &str) -> Button {
    
    let contents = &button_string[1..button_string.len() - 1];
    let parsed = match contents {
        "bksp" => Backspace,
        "oct" => Octal,
        st if st.parse::<i32>().is_ok() => Append(st.parse().unwrap()),
        st if st.contains("*") => Multiply(st[1..].parse().unwrap()),
        st if st.contains("/") => Divide(st[1..].parse().unwrap()),
        st => {
            println!("{st}");
            let (from, to) = st.split_once("->").unwrap();
            Replace(from.parse().unwrap(), to.parse().unwrap())
        }

    };
    return parsed; 
}

fn convert_to_octal(base10: i32) -> i32 {
    let mut acc = base10;
    let mut base8 = 0;
    let mut digit = 1;
    while acc != 0 {
        base8 += (acc % 8) * digit;
        digit *= 10;
        acc /= 8;
    }
    return base8;
}

fn apply(btn: &Button, number: i32) -> i32 {
    return match btn {
        Backspace => number / 10,
        Octal => convert_to_octal(number),
        Append(digit) => 10 * number + digit,
        Multiply(digit) => number * digit,
        Divide(digit) => number / digit,
        Replace(from, to) => number.to_string().replace(&from.to_string(), &to.to_string()).parse().unwrap()
    }
}

pub fn main() {
    let file = fs::read_to_string("input/05/input.txt").expect("Should have been able to read file.");
    let buttons: Vec<Button> = file.trim().split(" ").map(parse).collect();
    let max_presses = 3;

    let mut visited: HashSet<i32> = HashSet::new();
    let mut bfsq: VecDeque<(i32, i32)> = VecDeque::new();
    bfsq.push_back((0, 0));

    while bfsq.len() > 0 {
        let (current_number, steps) = bfsq.pop_front().unwrap();
        if !visited.contains(&current_number) {
            visited.insert(current_number);
            if steps < max_presses {
                for button in &buttons {
                    bfsq.push_back((apply(button, current_number), steps + 1));
                }
            }
        }
    }

    println!("Part 1: {}", visited.iter().sum::<i32>());


    visited.clear();
    bfsq.clear();
    bfsq.push_back((0, 0));
    while bfsq.len() > 0 {
        let (current_number, steps) = bfsq.pop_front().unwrap();
        if !visited.contains(&current_number) {
            visited.insert(current_number);
            for button in &buttons {
                let result = apply(button, current_number);
                if result <= 9999 {
                    bfsq.push_back((result, steps + 1));
                }
            }
        }
    }

    println!("Part 2: {}", visited.iter().sum::<i32>());

}
