// Advent of Code 2019: Exercise 1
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
            if let Ok(ok_line) = line {
                let mass: i32 = ok_line.parse::<i32>().unwrap();
                fuel_reqs_sum += (mass / 3) - 2;
            }
        }
    }
    println!("{}", fuel_reqs_sum);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
    where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
