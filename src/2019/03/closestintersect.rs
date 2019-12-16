// Advent of Code 2019: Exercise 3
// What is the Manhattan distance from the central port to the closest intersection?
//
// Each line in the input file is a comma separated value consisting of a direction and number of
// steps in that direction.
//
// Brute force idea: find all intersection points and then calculate the Manhattan distance of the
// point closest to the origin. This would involve comparing each 
use std::fs::File;
use std::path::Path;
use std::io::{self, BufRead};

fn main() {

    if let Ok(lines) = read_lines("./input") {
        for line in lines {
            if let Ok(wires) = line {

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
