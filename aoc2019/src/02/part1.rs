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

fn main() {
    let intcode = fs::read_to_string("./input").expect("something went wrong");
    let mut codes: Vec<i32> = intcode.split(",").map(|s| s.trim().parse().unwrap()).collect();
    // Restore program to "1202 program alarm"
    codes[1] = 12;
    codes[2] = 2;
    let mut i = 0;
    while i + 4 < codes.len() {
        println!("{:?}", &codes[i..(i+4)]);
        let opcode: i32 = codes[i as usize];
        println!("opcode: {}", opcode);
        let pos1val: i32 = codes[codes[(i+1) as usize] as usize];
        let pos2val: i32 = codes[codes[(i+2) as usize] as usize];
        println!("  pos1 val, pos2 val: {} {}", pos1val, pos2val);
        let outputpos: i32 = codes[(i+3) as usize];
        if opcode == 1 {
            codes[outputpos as usize] = pos1val + pos2val;
            println!("  index {} <- result {}", outputpos, codes[outputpos as usize]);
        } else if opcode == 2 {
            codes[outputpos as usize] = pos1val * pos2val;
            println!("  index {} <- result {}", outputpos, codes[outputpos as usize]);
        } else if opcode == 99 {
            break;
        } else {
            println!("  unrecognized opcode {} ", opcode);
        }
        i += 4;
    }
    println!("{}", codes[0]);
}

