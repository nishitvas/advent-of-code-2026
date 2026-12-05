use clap::Parser;
mod common;
use common::solution::Part;

mod day_01;

#[derive(Parser)]
struct Cli {
    /// Run solution for this day
    #[arg(long)]
    day: u8,
    /// Run solution for this part
    #[arg(long)]
    part: Option<u8>,
    /// Use demo input
    #[arg(long)]
    demo: bool,
}

fn main() {
    let args = Cli::parse();

    println!("======================");
    println!("Advent of Code - 2026!");
    println!("======================");

    let part: Part = match args.part {
        Some(1) => Part::ONE,
        Some(2) => Part::TWO,
        Some(_) => Part::ALL,
        None => Part::ALL,
    };

    match args.day {
        1 => day_01::solve(part, args.demo),
        _ => println!("Unsolved for day {:?}", args.day),
    }
}
