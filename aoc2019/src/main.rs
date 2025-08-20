use clap::{arg, command, value_parser};
use std::env;

mod day01 {
    include!("01/mod.rs");
}
mod day02 {
    include!("02/mod.rs");
}
mod day03 {
    include!("03/mod.rs");
}
mod day04 {
    include!("04/mod.rs");
}

fn main() {
    let matches = command!()
        .arg(arg!(<DAY> "The day to run (e.g., 01, 02, 03)").value_parser(value_parser!(String)))
        .get_matches();

    let day = matches.get_one::<String>("DAY").unwrap();

    // Change to the day's directory
    let day_path = format!("src/{}", day);
    env::set_current_dir(&day_path).expect(&format!("Failed to change to directory: {}", day_path));

    match day.as_str() {
        "01" => day01::solution::solve(),
        "02" => day02::solution::solve(),
        "03" => day03::solution::solve(),
        "04" => day04::solution::solve(),
        _ => println!("Day {} not implemented yet", day),
    }
}
