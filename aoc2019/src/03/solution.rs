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
use std::{cmp, fmt};

#[derive(Debug, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Point {{ x: {}, y: {}, }}", self.x, self.y)
    }
}

impl Point {
    fn manhattan_distance(&self) -> i32 {
        return self.x.abs() + self.y.abs();
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Orientation {
    Horizontal,
    Vertical,
}

struct WireSegment {
    start: Point,
    end: Point,
}

impl WireSegment {
    fn orientation(&self) -> Orientation {
        if self.start.x == self.end.x {
            return Orientation::Vertical;
        }
        if self.start.y == self.end.y {
            return Orientation::Horizontal;
        }

        panic!("Invalid WireSegment {}", self);
    }

    fn length(&self) -> i32 {
        match self.orientation() {
            Orientation::Horizontal => {
                return (self.end.x - self.start.x).abs();
            }
            Orientation::Vertical => {
                return (self.end.y - self.start.y).abs();
            }
        }
    }
}

impl fmt::Display for WireSegment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "WireSegment {{ x0: {}, y0: {}, x1: {}, y1: {} }}",
            self.start.x, self.start.y, self.end.x, self.end.y
        )
    }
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
            'R' => newx = prevx + value,
            'L' => newx = prevx - value,
            'U' => newy = prevy + value,
            'D' => newy = prevy - value,
            _ => panic!("Invalid code: {}", dir_code),
        };

        let segment = WireSegment {
            start: Point { x: prevx, y: prevy },
            end: Point { x: newx, y: newy },
        };
        segments.push(segment);

        prevx = newx;
        prevy = newy;
    }

    return segments;
}

fn find_intersection(wire1: &WireSegment, wire2: &WireSegment) -> Option<Point> {
    if wire1.orientation() == wire2.orientation() {
        return None;
    }

    if wire1.orientation() == Orientation::Horizontal {
        // wire2 should be vertical
        // w2's x must be in wire1's (start.x, end.x)
        // w1's y must be in wire2's start.y, end.y
        if (wire1.start.x <= wire2.start.x && wire2.start.x <= wire1.end.x
            || wire1.start.x >= wire2.start.x && wire2.start.x >= wire1.end.x)
            && (wire2.start.y <= wire1.start.y && wire1.start.y <= wire2.end.y
                || wire2.start.y >= wire1.start.y && wire1.start.y >= wire2.end.y)
        {
            return Some(Point {
                x: wire2.start.x,
                y: wire1.start.y,
            });
        }
    }

    if wire1.orientation() == Orientation::Vertical {
        // wire2 should be horizontal
        // w1's x must be in wire2's (start.x, end.x)
        // w2's y must be in wire1's start.y, end.y
        if (wire2.start.x <= wire1.start.x && wire1.start.x <= wire2.end.x
            || wire2.start.x >= wire1.start.x && wire1.start.x >= wire2.end.x)
            && (wire1.start.y <= wire2.start.y && wire2.start.y <= wire1.end.y
                || wire1.start.y >= wire2.start.y && wire2.start.y >= wire1.end.y)
        {
            return Some(Point {
                x: wire1.start.x,
                y: wire2.start.y,
            });
        }
    }

    return None;
}

pub fn solve() {
    part1();
    part2();
}

pub fn part1() {
    let mut wire_segments = vec![];
    if let Ok(lines) = common::read_lines("./input") {
        for line in lines {
            if let Ok(wire) = line {
                wire_segments.push(get_wire_segments(&wire))
            }
        }
    }

    // For each segment in wire 1, check all the perpendicular segments of wire 2.
    // We can make this assumption because it's a 2-d grid and the codes provided
    // in the input only change 1 direction at a time (either horizontal or vertical),
    // and on top of that, there are no 2 adjacent points in the input that are in the
    // same direction.
    let wire1_segments = &wire_segments[0];
    let wire2_segments = &wire_segments[1];

    let mut min_dist: i32 = -1;

    for i in 0..wire1_segments.len() {
        for j in 0..wire2_segments.len() {
            let intersection_point = find_intersection(&wire1_segments[i], &wire2_segments[j]);
            if intersection_point.is_some() {
                let dist = intersection_point.unwrap().manhattan_distance();
                if dist <= 0 {
                    continue;
                }
                if min_dist <= 0 {
                    min_dist = dist;
                    continue;
                }
                min_dist = cmp::min(min_dist, dist);
            }
        }
    }

    println!("Part 1: {}", min_dist);
}

pub fn part2() {
    let mut wire_segments = vec![];
    if let Ok(lines) = common::read_lines("./input") {
        for line in lines {
            if let Ok(wire) = line {
                wire_segments.push(get_wire_segments(&wire))
            }
        }
    }

    // For each segment in wire 1, check all the perpendicular segments of wire 2.
    // We can make this assumption because it's a 2-d grid and the codes provided
    // in the input only change 1 direction at a time (either horizontal or vertical),
    // and on top of that, there are no 2 adjacent points in the input that are in the
    // same direction.
    let wire1_segments = &wire_segments[0];
    let wire2_segments = &wire_segments[1];

    let mut min_dist: i32 = -1;
    let mut w1_length = 0;

    for i in 0..wire1_segments.len() {
        let mut w2_length = 0;
        for j in 0..wire2_segments.len() {
            let intersection_point = find_intersection(&wire1_segments[i], &wire2_segments[j]);
            if intersection_point.is_some() {
                let xy_point = intersection_point.unwrap();
                let delta_x: i32;
                let delta_y: i32;
                // Calculate the delta between the segments' start and intersection
                if wire1_segments[i].orientation() == Orientation::Horizontal {
                    delta_x = abs_delta(wire1_segments[i].start.x, xy_point.x);
                    delta_y = abs_delta(wire2_segments[j].start.y, xy_point.y);
                } else {
                    delta_x = abs_delta(wire2_segments[j].start.x, xy_point.x);
                    delta_y = abs_delta(wire1_segments[i].start.y, xy_point.y);
                }
                let dist = w1_length + w2_length + delta_x + delta_y;
                if min_dist <= 0 {
                    min_dist = dist;
                    continue;
                }
                min_dist = cmp::min(min_dist, dist);
            }
            w2_length += wire2_segments[j].length();
        }
        w1_length += wire1_segments[i].length();
    }

    println!("Part 2: {}", min_dist);
}

fn abs_delta(v1: i32, v2: i32) -> i32 {
    let d_v: i32;
    if v1 >= v2 {
        d_v = (v1 - v2).abs();
    } else {
        d_v = (v2 - v1).abs();
    }
    return d_v;
}
