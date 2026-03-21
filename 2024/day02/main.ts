import * as fs from 'fs';

let list: number[][] = [];

function read_input() {
  const lines: string[] = fs.readFileSync("input.txt", "utf-8").split("\n");

  for (const line of lines) {
    if (!line.trim()) continue;
    const currRow: number[] = process(line);
    list.push(currRow);
  };
}

function isSafeRow(row: number[]): Boolean {
  let isIncr: Boolean = row[0] < row[1];
  for (let i = 0; i < row.length - 1; i++) {
    const curr: number = row[i];
    const next: number = row[i + 1];
    const diff: number = Math.abs(next - curr);
    if (diff > 3 || diff < 1) {
      return false;
    }

    if ((isIncr && curr > next) || (!isIncr && curr < next)) {
      return false;
    }
  }
  return true;
}

function process(line: string): number[] {
  let row: number[] = [];
  const nums: string[] = line.split(" ");
  for (const num of nums) {
    row.push(+num);
  };
  return row;
}

function solve_part01() {
  let safe_count: number = 0;
  for (const row of list) {
    let isSafe: Boolean = isSafeRow(row);
    if (isSafe) {
      safe_count++;
    }
  }
  console.log(safe_count);
}

function solve_part02() {
  let safe_count: number = 0;

  for (const row of list) {
    const isSafe: Boolean = isSafeRow(row);
    if (isSafe) {
      safe_count++;
    }
    else {
      for (let i=0; i<row.length; i++) {
        const modified_list: number[] = [...row.slice(0, i), ...row.slice(i+1)];
        if (isSafeRow(modified_list)) {
          safe_count++;
          break;
        }
      }
    }
  }
  console.log(safe_count);
}


read_input();
solve_part01();
solve_part02();
