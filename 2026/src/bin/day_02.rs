use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

static DISTANCES: LazyLock<HashMap<char, i64>> =
    LazyLock::new(|| HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]));

fn main() {
    let file = match std::env::args().nth(1).as_deref() {
        Some("test") => "data/day_02/test.txt",
        _ => "data/day_02/input.txt",
    };

    let path = Path::new(file);
    let mut input: Vec<char> = std::fs::read_to_string(path)
        .expect("Unable to read file")
        .trim()
        .chars()
        .collect();

    let part_one_ans = part_one(&input);
    println!("Part One: {}", part_one_ans);

    let part_two_ans = part_two(&mut input);
    println!("Part Two: {}", part_two_ans);
}

fn part_one(input: &[char]) -> i64 {
    let mut total_distance = 0;
    let mut curr: char = 'r';

    for instruction in input {
        total_distance += get_distance(&curr, instruction);
        curr = *instruction;
    }

    total_distance
}

fn part_two(input: &mut [char]) -> i64 {
    input.sort_by_key(|a| get_distance(&'r', a));
    input.reverse();
    part_one(input)
}

fn get_distance(curr: &char, next: &char) -> i64 {
    let mut curr_distance: i64 = *DISTANCES.get(next).unwrap() - *DISTANCES.get(curr).unwrap();
    if curr_distance < 1 {
        curr_distance += 6;
    }

    curr_distance
}
