import * as fs from 'fs';

let nums_01: string[] = [];
let nums_02: string[] = [];

function read_input(path: string) {
  const content: string = fs.readFileSync(path, "utf-8");
  nums_01 = [...content.matchAll(/mul\((\d*,\d*)\)/g) ?? []].map(m => m[1])

  const cleaned: string = content.replace(/don't\(\).*?(?:do\(\)|$)/gs, "")
  nums_02 = [...cleaned.matchAll(/mul\((\d*,\d*)\)/gs) ?? []].map(m => m[1])
}

function solve_part01() {
  let solution: number = 0;
  for (const line of nums_01) {
    const parts: string[] = line.split(",");
    const num1: number = +parts[0];
    const num2: number = +parts[1];
    solution += num1 * num2;
  }

  console.log(solution);
}

function solve_part02() {
  let solution: number = 0;
  for (const line of nums_02) {
    const parts: string[] = line.split(",");
    const num1: number = +parts[0];
    const num2: number = +parts[1];
    solution += num1 * num2;
  }

  console.log(solution);
}

read_input("input.txt");
solve_part01();
solve_part02();
