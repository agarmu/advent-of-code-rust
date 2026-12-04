//! Encapsulates code that interacts with solution functions.
use std::fmt::{Debug, Display};
use std::process;
use std::process::Output;
use std::time::{Duration, Instant};

use crate::template::ANSI_BOLD;
use crate::template::{ANSI_RESET, Day, aoc_cli};

/// Autoref dispatch for `Option<T>` and `Result<T, E>` return types (`Some(val)`).
pub trait SpecializedResult {
    type Output;
    type Error;
    fn take_result(self) -> Result<Self::Output, String>
    where
        Self::Error: Debug;
}

impl<T> SpecializedResult for Option<Option<T>> {
    type Output = T;
    type Error = ();
    fn take_result(self) -> Result<T, String> {
        self.unwrap().ok_or_else(String::new)
    }
}

impl<T, E> SpecializedResult for Option<Result<T, E>> {
    type Output = T;
    type Error = E;
    fn take_result(self) -> Result<T, String>
    where
        E: Debug,
    {
        self.unwrap().map_err(|e| format!("{e:?}"))
    }
}

/// Fallback autoref dispatch for plain `T` return types (`Some(val)`).
pub trait FallbackResult {
    type Output;
    fn take_result(&mut self) -> Result<Self::Output, String>;
}

impl<T> FallbackResult for Option<T> {
    type Output = T;
    fn take_result(&mut self) -> Result<T, String> {
        Ok(self.take().unwrap())
    }
}

/// Rejects nested `Option`/`Result` outputs via autoref dispatch on `&Result<T, String>`.
#[diagnostic::on_unimplemented(
    message = "nested `Option` or `Result` return types are not allowed"
)]
pub trait FlatOutput {}

pub trait RejectNested {
    fn assert_flat(self)
    where
        Self: FlatOutput;
}

impl<T> RejectNested for &Result<Option<T>, String> {
    fn assert_flat(self)
    where
        Self: FlatOutput,
    {
    }
}

impl<T, E> RejectNested for &Result<Result<T, E>, String> {
    fn assert_flat(self)
    where
        Self: FlatOutput,
    {
    }
}

pub trait AcceptFlat {
    fn assert_flat(&self) {}
}

impl<T> AcceptFlat for &Result<T, String> {}

pub fn finish_part<T: Display>(
    result: Result<T, String>,
    duration: Duration,
    year: u16,
    day: Day,
    part: u8,
) {
    let part_str = format!("Part {part}");

    print_result(&result, &part_str, &format_duration(&duration));

    if let Ok(result) = result {
        submit_result(result, year, day, part);
    }
}

pub fn finish_parse<T>(result: Result<T, String>, duration: Duration, label: &str) -> Option<T> {
    print!("\r");
    match result {
        Ok(parsed) => {
            println!("{label}:{}", format_duration(&duration));
            Some(parsed)
        }
        Err(e) => {
            let suffix = if e.is_empty() {
                String::new()
            } else {
                format!(" {e}")
            };
            println!("{label}: ✖{suffix}             ");
            None
        }
    }
}

pub fn run_timed<I: Copy, T>(func: fn(I) -> T, input: I) -> (T, Duration) {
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

fn print_result<T: Display>(result: &Result<T, String>, part: &str, duration_str: &str) {
    let is_intermediate_result = duration_str.is_empty();

    match result {
        Ok(result) => {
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
        Err(e) => {
            let suffix = if e.is_empty() {
                String::new()
            } else {
                format!(" {e}")
            };
            if is_intermediate_result {
                print!("{part}: ✖{suffix}");
            } else {
                print!("\r");
                println!("{part}: ✖{suffix}             ");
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
