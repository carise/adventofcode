// Advent of Code 2018: Exercise 1
// Given the frequencies in the `input` file, starting from 0, calculate the resulting frequency.
// Each line contains a character '+' or '-' and a number.
// Examples:
//   +1, +1, +1 => 3
//   -1, -1, 2 => 0
//   +3, +2, -1 => 4
//
// I cobbled the code below from examples of how to read a file line-by-line (as an iterator),
// as well as sample code to parse slices of the string.
use std::fs::File;
use std::path::Path;
use std::io::{self, BufRead};

fn main() {
    let mut final_freq = 0;
    if let Ok(lines) = read_lines("./input") {
        for line in lines {
            if let Ok(delta) = line {
                let op = &delta[0..1];
                let f: i32 =  delta[1..].parse::<i32>().unwrap();
                if op.trim() == "+" {
                    final_freq += f;
                }
                if op.trim() == "-" {
                    final_freq -= f;
                }
            }
        }
    }
    println!("{}", final_freq);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
