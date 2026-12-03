/// Encapsulates code that interacts with solution functions.
use std::fmt::{Debug, Display};
use std::process;
use std::process::Output;
use std::time::{Duration, Instant};

use crate::template::ANSI_BOLD;
use crate::template::{ANSI_RESET, Day, aoc_cli};

pub fn run_part<I: Copy, T: Display>(
    func: fn(I) -> Option<T>,
    input: I,
    year: u16,
    day: Day,
    part: u8,
) {
    let part_str = format!("Part {part}");

    let (result, duration) = run_timed(func, input);

    print_result(&result, &part_str, &format_duration(&duration));

    if let Some(result) = result {
        submit_result(result, year, day, part);
    }
}

/// The return type of a `parse` function: either `Option<T>` or `Result<T, E>`.
pub trait ParseResult {
    type Output;
    fn is_ok(&self) -> bool;
    fn into_parsed(self) -> Result<Self::Output, String>;
}

impl<T> ParseResult for Option<T> {
    type Output = T;
    fn is_ok(&self) -> bool {
        self.is_some()
    }
    fn into_parsed(self) -> Result<T, String> {
        self.ok_or_else(String::new)
    }
}

impl<T, E: Debug> ParseResult for Result<T, E> {
    type Output = T;
    fn is_ok(&self) -> bool {
        self.is_ok()
    }
    fn into_parsed(self) -> Result<T, String> {
        self.map_err(|e| format!("{e:?}"))
    }
}

pub fn run_parse<I: Copy, P: ParseResult>(func: fn(I) -> P, input: I) -> Option<P::Output> {
    let (result, duration) = run_timed(func, input);

    print!("\r");
    match result.into_parsed() {
        Ok(parsed) => {
            println!("Parser:{}", format_duration(&duration));
            Some(parsed)
        }
        Err(e) => {
            println!("Parser: ✖ {e}             ");
            None
        }
    }
}

fn run_timed<I: Copy, T>(func: fn(I) -> T, input: I) -> (T, Duration) {
    let timer = Instant::now();
    let result = {
        #[cfg(feature = "dhat-heap")]
        let _profiler = dhat::Profiler::new_heap();

        func(input)
    };
    (result, timer.elapsed())
}

fn format_duration(duration: &Duration) -> String {
    format!(" ({duration:.1?})")
}

fn print_result<T: Display>(result: &Option<T>, part: &str, duration_str: &str) {
    let is_intermediate_result = duration_str.is_empty();

    match result {
        Some(result) => {
            if result.to_string().contains('\n') {
                let str = format!("{part}: ▼ {duration_str}");
                if is_intermediate_result {
                    print!("{str}");
                } else {
                    print!("\r");
                    println!("{str}");
                    println!("{result}");
                }
            } else {
                let str = format!("{part}: {ANSI_BOLD}{result}{ANSI_RESET}{duration_str}");
                if is_intermediate_result {
                    print!("{str}");
                } else {
                    print!("\r");
                    println!("{str}");
                }
            }
        }
        None => {
            if is_intermediate_result {
                print!("{part}: ✖");
            } else {
                print!("\r");
                println!("{part}: ✖             ");
            }
        }
    }
}

/// Parse the arguments passed to `solve` and try to submit one part of the solution if:
///  1. we are in `--release` mode.
///  2. aoc-cli is installed.
fn submit_result<T: Display>(
    result: T,
    year: u16,
    day: Day,
    part: u8,
) -> Option<Result<Output, aoc_cli::AocCommandError>> {
    let part_submit = match pico_args::Arguments::from_env().opt_value_from_str::<_, u8>("--submit")
    {
        Ok(Some(part_submit)) => part_submit,
        Ok(None) => return None,
        Err(_) => {
            eprintln!("Unexpected command-line input. Format: cargo solve 1 --submit 1");
            process::exit(1);
        }
    };

    if part_submit != part {
        return None;
    }

    if aoc_cli::check().is_err() {
        eprintln!(
            "command \"aoc\" not found or not callable. Try running \"cargo install aoc-cli\" to install it."
        );
        process::exit(1);
    }

    println!("Submitting result via aoc-cli...");
    Some(aoc_cli::submit(year, day, part, &result.to_string()))
}
