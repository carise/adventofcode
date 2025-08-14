use clap::{arg, command, value_parser};

fn main() {
    let matches = command!() // requires `cargo` feature
        .arg(arg!([day] "AoC day (zero-prefixed if single-digit number)").required(true))
        .arg(
            arg!(
                --year <YEAR> "Advent of Code year"
            )
            .value_parser(value_parser!(String))
            .default_value("2019"),
        )
        .get_matches();

    let year = matches.get_one::<String>("year");
    let day = matches.get_one::<String>("day");

    if year.is_none() {
        panic!("Invalid year: {:?}", year)
    }

    if day.is_none() {
        panic!("Invalid day: {:?}", day)
    }
    
    let directory = format!("{}/{}", year.unwrap(), day.unwrap());
    println!("Directory: {directory}");


}
