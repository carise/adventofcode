// Advent of Code 2019: Exercise 2
//
// Read an "Intcode" program. The program is read 4 positions at a time, starting with an opcode,
// followed by two positions to operate on, and the position for the output.
//
// Opcodes:
//   1 - add
//   2 - multiply
//   99 - terminate program
//   other - unknown, something went wrong
use std::fs;

pub fn solve() {
    part1();
    part2();
}

fn part1() {
    let intcode = fs::read_to_string("./input").expect("something went wrong");
    let mut codes: Vec<i32> = intcode
        .split(",")
        .map(|s| s.trim().parse().unwrap())
        .collect();
    // Restore program to "1202 program alarm"
    codes[1] = 12;
    codes[2] = 2;
    let mut i = 0;
    while i + 4 < codes.len() {
        // println!("{:?}", &codes[i..(i + 4)]);
        let opcode: i32 = codes[i as usize];
        // println!("opcode: {}", opcode);
        let pos1val: i32 = codes[codes[(i + 1) as usize] as usize];
        let pos2val: i32 = codes[codes[(i + 2) as usize] as usize];
        // println!("  pos1 val, pos2 val: {} {}", pos1val, pos2val);
        let outputpos: i32 = codes[(i + 3) as usize];
        if opcode == 1 {
            codes[outputpos as usize] = pos1val + pos2val;
            // println!(
            //     "  index {} <- result {}",
            //     outputpos, codes[outputpos as usize]
            // );
        } else if opcode == 2 {
            codes[outputpos as usize] = pos1val * pos2val;
            // println!(
            //     "  index {} <- result {}",
            //     outputpos, codes[outputpos as usize]
            // );
        } else if opcode == 99 {
            break;
        } else {
            println!("  unrecognized opcode {} ", opcode);
        }
        i += 4;
    }
    println!("Part 1: {}", codes[0]);
}

fn part2() {
    let output: i32 = 19690720; // 100*noun + verb is 6472, (noun, verb) is (64, 72)
    let intcode = fs::read_to_string("./input").expect("something went wrong");
    let mut total_iterations: i32 = 0;
    // brute force
    for noun in 0..100 {
        for verb in 0..100 {
            total_iterations += 1;
            let result = calculate_output(&intcode, noun, verb);
            if result == output {
                println!(
                    "Part 2: {} (took {} iterations)",
                    100 * noun + verb,
                    total_iterations
                );
                return;
            }
        }
    }
}

fn calculate_output(intcode: &str, noun: i32, verb: i32) -> i32 {
    let mut codes: Vec<i32> = intcode
        .split(",")
        .map(|s| s.trim().parse().unwrap())
        .collect();
    // Restore program to "1202 program alarm"
    codes[1] = noun;
    codes[2] = verb;

    let mut i = 0;
    while i + 4 < codes.len() {
        // println!("{:?}", &codes[i..(i + 4)]);
        let opcode: i32 = codes[i as usize];
        // println!("opcode: {}", opcode);
        let pos1val: i32 = codes[codes[(i + 1) as usize] as usize];
        let pos2val: i32 = codes[codes[(i + 2) as usize] as usize];
        // println!("  pos1 val, pos2 val: {} {}", pos1val, pos2val);
        let outputpos: i32 = codes[(i + 3) as usize];
        if opcode == 1 {
            codes[outputpos as usize] = pos1val + pos2val;
            // println!(
            //     "  index {} <- result {}",
            //     outputpos, codes[outputpos as usize]
            // );
        } else if opcode == 2 {
            codes[outputpos as usize] = pos1val * pos2val;
            // println!(
            //     "  index {} <- result {}",
            //     outputpos, codes[outputpos as usize]
            // );
        } else if opcode == 99 {
            break;
        } else {
            println!("  unrecognized opcode {} ", opcode);
        }
        i += 4;
    }
    // println!("Part 2: {}", codes[0]);
    return codes[0];
}
