use std::collections::HashSet;
use std::path::Path;

fn main() {
    let file = match std::env::args().nth(1).as_deref() {
        Some("test") => "data/day_05/test.txt",
        _ => "data/day_05/input.txt",
    };

    let path = Path::new(file);
    let input: Vec<String> = std::fs::read_to_string(path)
        .expect("Unable to read file")
        .trim()
        .split(' ')
        .map(|s| s.to_string())
        .collect();

    let mut path: Vec<String> = Vec::new();
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut set: HashSet<u128> = HashSet::new();

    backtrack(&mut path, &input, &mut out, &mut set);

    let part_one: u128 = set.iter().sum();
    println!("Part One: {}", part_one);

    let mut seen: HashSet<u128> = HashSet::new();
    explore(0, &input, &mut seen);
    let part_two: u128 = seen.iter().sum();
    println!("Part Two: {}", part_two);
}

fn backtrack(
    path: &mut Vec<String>,
    input: &[String],
    out: &mut Vec<Vec<String>>,
    set: &mut HashSet<u128>,
) {
    let res = calculate(path.clone());
    if !set.contains(&res) && res > 0 {
        set.insert(res);
        out.push(path.clone());
    }

    if path.len() == 3 {
        return;
    }

    for i in input {
        path.push(i.to_string());
        backtrack(path, input, out, set);
        path.pop();
    }
}

fn calculate(ops: Vec<String>) -> u128 {
    let mut curr_ans: u128 = 0;
    for instruction in &ops {
        curr_ans = press(curr_ans, instruction);
    }
    curr_ans
}

fn press(mut curr_ans: u128, instruction: &str) -> u128 {
    let op = instruction.trim_start_matches('[').trim_end_matches(']');

    if let Some(num) = op.strip_prefix('*') {
        curr_ans *= num.parse::<u128>().unwrap();
    } else if let Some(num) = op.strip_prefix('/') {
        curr_ans /= num.parse::<u128>().unwrap();
    } else if op == "oct" {
        curr_ans = format!("{:o}", curr_ans).parse().unwrap();
    } else if op == "bksp" {
        let mut temp = curr_ans.to_string();
        temp.pop();
        curr_ans = temp.parse().unwrap_or(0);
    } else if let Some((from, to)) = op.split_once("->") {
        curr_ans = curr_ans.to_string().replace(from, to).parse().unwrap();
    } else {
        curr_ans = format!("{curr_ans}{op}").parse().unwrap();
    }

    curr_ans
}

fn move_to_end(input: &[char], pos: &mut usize) {
    while input[*pos] != ']' {
        *pos += 1;
    }
    *pos += 1;
}

fn get_num(input: &[char], pos: &mut usize) -> i64 {
    let start = *pos;
    while input[*pos] != ']' {
        *pos += 1
    }
    let num_str: String = input[start..*pos - 1].iter().collect();
    let num: i64 = num_str.parse().unwrap();
    *pos += 1;

    num
}

fn explore(value: u128, input: &[String], seen: &mut HashSet<u128>) {
    if seen.contains(&value) {
        return;
    }
    seen.insert(value);

    for i in input {
        let mut next = press(value, i);
        if next > 9999 {
            next = value;
        }
        explore(next, input, seen);
    }
}
