use std::{collections::HashMap, env, fs, path::Path};

fn main() {
    let file = match env::args().nth(1).as_deref() {
        Some("test") => "test.txt",
        _ => "input.txt",
    };

    let path = Path::new(file);
    let input: Vec<u64> = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Could not read {}:{}", path.display(), e))
        .lines()
        .map(|line| line.to_string())
        .map(|line| line.parse::<u64>().unwrap())
        .collect();

    let part_one_ans: u64 = part_one(&input);
    println!("Part One: {}", part_one_ans);

    let part_two_ans: u64 = part_two(&input);
    println!("Part Two: {}", part_two_ans);
}

fn part_one(input: &[u64]) -> u64 {
    let mut freq: HashMap<u64, u64> = HashMap::new();
    for num in input {
        *freq.entry(*num).or_insert(0) += 1;
    }
    let num_count = freq.keys().len();
    let mut bucket: Vec<Vec<u64>> = vec![vec![]; num_count + 1];

    for (key, val) in freq {
        bucket[val as usize].push(key);
    }

    let mut product = 1;
    let mut count = 0;

    for list in bucket.iter().rev() {
        for num in list {
            product *= num;
            count += 1
        }
        if count >= 3 {
            return product;
        }
    }

    product
}

fn part_two(input: &[u64]) -> u64 {
    let mut freq: HashMap<u64, u64> = HashMap::new();
    for num in input {
        *freq.entry(*num).or_insert(0) += 1;
    }
    let num_count = freq.keys().len();
    let mut bucket: Vec<Vec<u64>> = vec![vec![]; num_count + 1];

    for (key, val) in freq {
        bucket[val as usize].push(key);
    }

    let mut product = 1;
    let mut count = 0;

    for list in bucket {
        for num in list {
            product *= num;
            count += 1
        }
        if count >= 3 {
            return product;
        }
    }

    product
}
