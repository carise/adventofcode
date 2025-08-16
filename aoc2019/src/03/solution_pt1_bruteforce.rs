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
use std::cmp;
use std::collections::HashSet;
use std::fmt;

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

pub fn solve() {
    let mut point_sets = vec![];
    if let Ok(lines) = common::read_lines("./input") {
        for line in lines {
            if let Ok(wire) = line {
                let points = explode_points(&wire);
                point_sets.push(points);
            }
        }
    }
    let intersections = point_sets[0].intersection(&point_sets[1]);
    let mut min_dist: i32 = -1;
    for point in intersections {
        if point.x == 0 && point.y == 0 {
            continue;
        }
        let dist = point.x.abs() + point.y.abs();
        if min_dist < 0 {
            min_dist = dist;
            continue;
        }
        println!("{point} => {dist}");
        min_dist = cmp::min(min_dist, dist);
    }
    println!("{}", min_dist);
}

fn explode_points(wire: &str) -> HashSet<Point> {
    let points_with_dir = wire.split(",").collect::<Vec<&str>>();
    let mut points = HashSet::new();
    // assume the first point starts at (0,0)
    let mut prevx = 0;
    let mut prevy = 0;
    for point in points_with_dir {
        let mut newx = prevx;
        let mut newy = prevy;
        let dir_code = point.chars().nth(0).unwrap();
        let value = &point[1..].parse::<i32>().unwrap();
        match dir_code {
            'R' => {
                newx = prevx + value;
                for i in prevx..newx {
                    let point = Point { x: i, y: prevy };
                    points.insert(point);
                }
            }
            'L' => {
                newx = prevx - value;
                for i in newx..prevx {
                    let point = Point { x: i, y: prevy };
                    points.insert(point);
                }
            }
            'U' => {
                newy = prevy + value;
                for i in prevy..newy {
                    let point = Point { x: prevx, y: i };
                    points.insert(point);
                }
            }
            'D' => {
                newy = prevy - value;
                for i in newy..prevy {
                    let point = Point { x: prevx, y: i };
                    points.insert(point);
                }
            }
            _ => panic!("Invalid code: {}", dir_code),
        };

        prevx = newx;
        prevy = newy;
    }

    return points;
}
