use std::process;

use advent_of_code::template::Day;

include!(concat!(env!("OUT_DIR"), "/modules.rs"));
include!(concat!(env!("OUT_DIR"), "/solutions.rs"));

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(year), Some(day)) = (
        args.next().and_then(|y| y.parse::<u16>().ok()),
        args.next().and_then(|d| d.parse::<Day>().ok()),
    ) else {
        eprintln!("Usage: aoc <year> <day> [--submit <part>]");
        process::exit(1);
    };

    match SOLUTIONS.iter().find(|&&(y, d, _)| y == year && d == day) {
        Some((_, _, run)) => run(),
        None => {
            eprintln!(
                "No solution for {year} day {day}. Run `cargo scaffold {} --year {year}` to create it.",
                day.as_u8()
            );
            process::exit(1);
        }
    }
}
