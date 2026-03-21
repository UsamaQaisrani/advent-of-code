import * as fs from "fs";

let left: number[] = []
let right: number[] = []
let rightMap: Map<number, number> = new Map<number, number>();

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

  const currCount: number = rightMap.get(rightNum) ?? 0;
  rightMap.set(rightNum, currCount+1)
}

function solve_part01() {
  let total_distance: number = 0

  for (let i = 0; i < left.length; i++) {
    const diff = Math.abs(right[i] - left[i])
    total_distance += diff
  }

  console.log(total_distance)
}

function solve_part02() {
  let sim_score: number = 0

  for (const num of left) {
    sim_score += num * (rightMap.get(num) ?? 0)
  }

  console.log(sim_score)
}

read_input("input.txt");
solve_part01();
solve_part02();
