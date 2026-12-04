use std::collections::HashSet;
use std::path::Path;

fn main() {
    let file = match std::env::args().nth(1).as_deref() {
        Some("test") => "data/day_04/test.txt",
        _ => "data/day_04/input.txt",
    };
    let path = Path::new(file);
    let input: Vec<Vec<char>> = std::fs::read_to_string(path)
        .expect("Unable to read file")
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let part_one = part_one(&input);
    println!("Part One: {}", part_one);

    let part_two = part_two(&input);
    println!("Part Two: {}", part_two);
}

fn part_one(input: &[Vec<char>]) -> i64 {
    let mut count = 0;
    for line in input {
        // Get distinct characters in the line
        let mut curr_set: HashSet<&char> = HashSet::new();
        for c in line {
            if c == &'?' {
                continue;
            }
            curr_set.insert(c);
        }

        let start = 1.max(curr_set.len());
        for p in start..=line.len() {
            if fits(p, line) {
                count += p as i64;
                break;
            }
        }
    }

    count
}

fn fits(p: usize, line: &[char]) -> bool {
    for k in 0..p {
        let mut color = '?';
        for i in (k..line.len()).step_by(p) {
            if line[i] == '?' {
                continue;
            }
            if color == '?' {
                color = line[i];
            } else if color != line[i] {
                return false;
            }
        }
    }

    true
}

fn part_two(input: &[Vec<char>]) -> i64 {
    let line: Vec<char> = input.iter().flatten().copied().collect();

    for p in 1..=line.len() {
        if fits(p, &line) {
            return p as i64;
        }
    }

    0
}
