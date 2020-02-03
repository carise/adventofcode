// Advent of Code 2019: Exercise 3
// What is the Manhattan distance from the central port to the closest intersection?
//
// Each line in the input file is a comma separated value consisting of a direction and number of
// steps in that direction.
//
// Brute force idea:
//  * Determine each line segment, made up of points.
//  * For each line segment in the first wire, check if any of the second wire's line segments cross.
//  * For each intersection, calculate Manhattan distance.
//  * Return minimum Manhattan distance.
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

struct WireSegment {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

fn main() {
    if let Ok(wires) = read_lines("./input") {
        for wire in wires {
            // a wire consists of 1 or more line segments

            if let Ok(segment) = segment {}
        }
    }
    println!("{}", fuel_reqs_sum);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
    where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn wire_segments(wire: &str) -> Vec<WireSegment> {

}
