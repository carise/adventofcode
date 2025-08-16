// Advent of Code 2019: Exercise 3
// What is the Manhattan distance from the central port to the closest intersection?
//
// Each line in the input file is a comma separated value consisting of a direction and number of
// steps in that direction. Assume there are 2 wires, so 2 lines in the input file.
//
// Brute force idea:
//  * Determine each line segment, made up of points.
//  * For each line segment in the first wire, check if any of the second wire's line segments cross.
//  * For each intersection, calculate Manhattan distance.
//  * Return minimum Manhattan distance.
use aoc2019::common;
use std::fmt;

struct WireSegment {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

impl fmt::Display for WireSegment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "WireSegment {{ x0: {}, y0: {}, x1: {}, y1: {} }}",
            self.x0, self.y0, self.x1, self.y1
        )
    }
}

pub fn solve() {
    let mut wire_segments = vec![];
    if let Ok(lines) = common::read_lines("./input") {
        for line in lines {
            if let Ok(wire) = line {
                wire_segments.push(get_wire_segments(&wire))
            }
        }
    }

    println!("{}", 0);
}

fn get_wire_segments(wire: &str) -> Vec<WireSegment> {
    let mut segments = vec![];
    let points = wire.split(",").collect::<Vec<&str>>();
    // assume the first point starts at (0,0)
    let mut prevx = 0;
    let mut prevy = 0;
    for point in points {
        let mut newx = prevx;
        let mut newy = prevy;
        let dir_code = point.chars().nth(0).unwrap();
        let value = &point[1..].parse::<i32>().unwrap();
        match dir_code {
            'R' => newx += value,
            'L' => newx -= value,
            'U' => newy += value,
            'D' => newy -= value,
            _ => panic!("Invalid code: {}", dir_code),
        };

        let segment = WireSegment {
            x0: prevx,
            y0: prevy,
            x1: newx,
            y1: newy,
        };
        println!("{}", segment);
        segments.push(segment);

        prevx = newx;
        prevy = newy;
    }

    return segments;
}
