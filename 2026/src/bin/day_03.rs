use std::path::Path;
fn main() {
    let file = match std::env::args().nth(1).as_deref() {
        Some("test") => "data/day_03/test.txt",
        _ => "data/day_03/input.txt",
    };
    let path = Path::new(file);
    let input: Vec<Vec<char>> = std::fs::read_to_string(path)
        .expect("Unable to read file")
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let part_one = part_one(&input);
    println!("Part One: {part_one}");

    let part_two = part_two(&input);
    println!("Part Two: {part_two}");
}

fn part_one(input: &[Vec<char>]) -> i64 {
    let rows: usize = input.len();
    let cols: usize = input[0].len();
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if input[r][c] == '#' {
                count += expand(r, c, input);
            }
        }
    }

    count
}

fn expand(r: usize, c: usize, grid: &[Vec<char>]) -> i64 {
    let mut count = 0;

    for d in 1..grid.len() {
        let top_right = valid(r, c + d, grid);
        let bottom_left = valid(r + d, c, grid);
        let bottom_right = valid(r + d, c + d, grid);

        if top_right && bottom_left && bottom_right {
            count += 1;
        }
    }

    count
}

fn valid(r: usize, c: usize, grid: &[Vec<char>]) -> bool {
    r < grid.len() && c < grid[0].len() && grid[r][c] == '#'
}

fn part_two(input: &[Vec<char>]) -> i64 {
    let rows: usize = input.len();
    let cols: usize = input[0].len();
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if input[r][c] == '#' {
                count += expand(r, c, input);
                count += expand_rotated(r, c, input);
            }
        }
    }

    count
}

fn expand_rotated(r: usize, c: usize, grid: &[Vec<char>]) -> i64 {
    let mut count = 0;
    for nr in r + 1..grid.len() {
        for nc in c + 1..grid[0].len() {
            if valid(nr, nc, grid) {
                let down = nr - r;
                let right = nc - c;

                if down > c {
                    continue;
                }

                let bottom = valid(nr + right, nc - down, grid);
                let left = valid(r + right, c - down, grid);

                if bottom && left {
                    count += 1;
                }
            }
        }
    }

    count
}
