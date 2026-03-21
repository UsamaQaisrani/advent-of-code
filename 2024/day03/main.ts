import * as fs from 'fs';

let nums: string[] = [];

function read_input(path: string) {
  const content: string = fs.readFileSync(path, "utf-8");
  nums = [...content.matchAll(/mul\((\d*,\d*)\)/g) ?? []].map(m => m[1])
}

function solve_part01() {
  let solution: number = 0
  for (const line of nums) {
    const parts: string[] = line.split(",");
    const num1: number = +parts[0];
    const num2: number = +parts[1];
    solution += num1 * num2;
  }

  console.log(solution);
}

read_input("input.txt");
solve_part01();
