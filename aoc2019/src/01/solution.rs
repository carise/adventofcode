// Advent of Code 2019: Exercise 2
// Fuel required to launch a given module is based on its mass. Specifically, to find the fuel
// required for a module, take its mass, divide by three, round down, and subtract 2.
//
// I cobbled the code below from examples of how to read a file line-by-line (as an iterator),
// as well as sample code to parse slices of the string.
use aoc2019::common;

pub fn solve() {
    part1();
    part2();
}

pub fn part1() {
    let mut fuel_reqs_sum = 0;
    if let Ok(lines) = common::read_lines("./input") {
        for line in lines {
            if let Ok(ok_line) = line {
                let mass: i32 = ok_line.parse::<i32>().unwrap();
                fuel_reqs_sum += (mass / 3) - 2;
            }
        }
    }
    println!("Part 1: {}", fuel_reqs_sum);
}

pub fn part2() {
    let mut fuel_reqs_sum = 0;
    if let Ok(lines) = common::read_lines("./input") {
        for line in lines {
            if let Ok(module) = line {
                let mass: i32 = module.parse::<i32>().unwrap();
                fuel_reqs_sum += calculate_total_fuel(mass);
            }
        }
    }
    println!("Part 2: {}", fuel_reqs_sum);
}

fn calculate_total_fuel(initial_mass: i32) -> i32 {
    let mut total_fuel = 0;
    let mut mass = initial_mass;
    loop {
        mass = (mass / 3) - 2;
        if mass < 0 {
            break;
        }
        total_fuel += mass;
    }
    return total_fuel;
}
