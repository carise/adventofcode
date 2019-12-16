// Advent of Code 2019: Exercise 2
// Fuel required to launch a given module is based on its mass. Specifically, to find the fuel
// required for a module, take its mass, divide by three, round down, and subtract 2.
//
// I cobbled the code below from examples of how to read a file line-by-line (as an iterator),
// as well as sample code to parse slices of the string.
use std::fs::File;
use std::path::Path;
use std::io::{self, BufRead};

fn main() {
    let mut fuel_reqs_sum = 0;
    if let Ok(lines) = read_lines("./input") {
        for line in lines {
            if let Ok(module) = line {
                let mass: i32 = module.parse::<i32>().unwrap();
                fuel_reqs_sum += calculate_total_fuel(mass);
            }
        }
    }
    println!("{}", fuel_reqs_sum);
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

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
    where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
