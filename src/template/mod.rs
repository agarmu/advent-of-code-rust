use std::{env, fs};

pub mod aoc_cli;
pub mod bench;
pub mod commands;
pub mod runner;

pub use day::*;

mod day;
mod readme_benchmarks;
mod run_multi;
mod timings;

pub const ANSI_ITALIC: &str = "\x1b[3m";
pub const ANSI_BOLD: &str = "\x1b[1m";
pub const ANSI_RESET: &str = "\x1b[0m";

pub fn create_parent_dir(path: &str) -> std::io::Result<()> {
    match std::path::Path::new(path).parent() {
        Some(parent) => fs::create_dir_all(parent),
        None => Ok(()),
    }
}

#[must_use]
pub fn get_data_path(year: u16, folder: &str, day: Day, suffix: &str) -> String {
    format!("data/{year}/{folder}/{day}{suffix}")
}

/// Helper function that reads a text file to a string.
#[must_use]
pub fn read_file(folder: &str, year: u16, day: Day) -> String {
    let cwd = env::current_dir().unwrap();
    let filepath = cwd.join(get_data_path(year, folder, day, ".txt"));
    let f = fs::read_to_string(filepath);
    f.expect("could not open input file")
}

/// Runs a part on the parsed example input, e.g. `example!(part_one)`.
/// Pass a part number to use that part's own example file, e.g. `example!(part_two, 2)` reads `DD-2.txt`.
#[macro_export]
macro_rules! example {
    ($part:ident) => {
        $crate::example!(@run $part, $crate::template::read_file("examples", YEAR, DAY))
    };
    ($part:ident, $n:expr) => {
        $crate::example!(@run $part, $crate::template::read_file_part("examples", YEAR, DAY, $n))
    };
    (@run $part:ident, $input:expr) => {
        $part(
            &$crate::template::runner::ParseResult::into_parsed(parse(&$input)).unwrap(),
        )
    };
}

/// Helper function that reads a text file to string, appending a part suffix. E.g. like `01-2.txt`.
#[must_use]
pub fn read_file_part(folder: &str, year: u16, day: Day, part: u8) -> String {
    let cwd = env::current_dir().unwrap();
    let filepath = cwd.join(get_data_path(year, folder, day, &format!("-{part}.txt")));
    let f = fs::read_to_string(filepath);
    f.expect("could not open input file")
}

/// Returns the path of the solution module for a given year and day.
#[must_use]
pub fn get_path_for_solution(year: u16, day: Day) -> String {
    format!("./src/solutions/{year}/{day}.rs")
}

/// Creates the constants `YEAR` and `DAY` and the `run` function that sets up the input and runner for each part.
///
/// The optional, third parameter (1 or 2) allows you to only run a single part of the solution.
#[macro_export]
macro_rules! solution {
    ($year:expr, $day:expr) => {
        $crate::solution!(@impl $year, $day, [part_one, 1] [part_two, 2]);
    };
    ($year:expr, $day:expr, 1) => {
        $crate::solution!(@impl $year, $day, [part_one, 1]);
    };
    ($year:expr, $day:expr, 2) => {
        $crate::solution!(@impl $year, $day, [part_two, 2]);
    };

    (@impl $year:expr, $day:expr, $( [$func:expr, $part:expr] )*) => {
        pub const YEAR: u16 = $year;
        /// The current day.
        pub const DAY: $crate::template::Day = $crate::day!($day);

        pub fn run() {
            use $crate::template::runner::*;
            let input = $crate::template::read_file("inputs", YEAR, DAY);
            let Some(parsed) = run_parse(parse, input.as_str()) else {
                return;
            };
            $( run_part($func, &parsed, YEAR, DAY, $part); )*
        }

        pub fn bench(c: &mut $crate::template::bench::Criterion) {
            use $crate::template::bench::*;
            let Some(input) = read_input(YEAR, DAY) else {
                return;
            };
            let mut group = group(c, YEAR, DAY, input.len());
            let Some(parsed) = bench_parse(&mut group, parse, input.as_str()) else {
                return;
            };
            $( bench_part(&mut group, $part, $func, &parsed); )*
        }
    };
}
