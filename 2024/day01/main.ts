import * as fs from "fs";

let left: number[] = []
let right: number[] = []

function read_input(path: string) {
  const lines: string[] = fs.readFileSync(path, "utf-8").split("\n");
  for (const line of lines) {
    if (!line.trim()) continue;
    process(line)
  }
  left.sort()
  right.sort()
}

function process(line: string) {
  const parts: string[] = line.split(" ")
  const leftNum: number = +parts[0]
  const rightNum: number = +parts[parts.length-1]
  left.push(leftNum)
  right.push(rightNum)
}

function solve_part01() {
  let total_distance: number = 0

  for (let i = 0; i < left.length; i++) {
    const diff = Math.abs(right[i] - left[i])
    total_distance += diff
  }

  console.log(total_distance)
}

read_input("input.txt");
// solve_part01();
