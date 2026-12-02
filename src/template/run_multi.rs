use std::io;

use crate::template::{ANSI_BOLD, ANSI_ITALIC, ANSI_RESET, Day};

use super::timings::{Timing, Timings};

pub fn run_multi(
    year: u16,
    days_to_run: &[Day],
    is_release: bool,
    is_timed: bool,
) -> Option<Timings> {
    let mut timings: Vec<Timing> = Vec::with_capacity(days_to_run.len());

    let mut need_space = false;

    for &day in days_to_run {
        if need_space {
            println!();
        }
        need_space = true;

        println!("{ANSI_BOLD}{year} Day {day}{ANSI_RESET}");
        println!("------------");

        let output = child_commands::run_solution(year, day, is_timed, is_release).unwrap();

        if output.is_empty() {
            println!("Not solved.");
        } else {
            let val = child_commands::parse_exec_time(&output, year, day);
            timings.push(val);
        }
    }

    if is_timed {
        let timings = Timings { data: timings };
        let total_millis = timings.total_millis();
        println!(
            "\n{ANSI_BOLD}Total (Run):{ANSI_RESET} {ANSI_ITALIC}{total_millis:.2}ms{ANSI_RESET}"
        );
        Some(timings)
    } else {
        None
    }
}

#[allow(dead_code)]
#[derive(Debug)]
pub enum Error {
    BrokenPipe,
    IO(io::Error),
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::IO(e)
    }
}

/// All solutions live in isolated binaries.
/// This module encapsulates interaction with these binaries, both invoking them as well as parsing the timing output.
pub mod child_commands {
    use super::Error;
    use crate::template::{Day, get_path_for_solution};
    use std::{
        io::{BufRead, BufReader},
        path::Path,
        process::{Command, Stdio},
        thread,
    };

    /// Run the solution of a given year and day
    pub fn run_solution(
        year: u16,
        day: Day,
        is_timed: bool,
        is_release: bool,
    ) -> Result<Vec<String>, Error> {
        // skip command invocation for days that have not been scaffolded yet.
        if !Path::new(&get_path_for_solution(year, day)).exists() {
            return Ok(vec![]);
        }

        let year_str = year.to_string();
        let day_padded = day.to_string();
        let mut args = vec!["run", "--quiet", "--bin", "aoc"];

        if is_release {
            args.push("--release");
        }

        args.extend(["--", &year_str, &day_padded]);

        if is_timed {
            // mirror `--time` flag to child invocations.
            args.push("--time");
        }

        // spawn child command with piped stdout/stderr.
        // forward output to stdout/stderr while grabbing stdout lines.

        let mut cmd = Command::new("cargo")
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdout = BufReader::new(cmd.stdout.take().ok_or(super::Error::BrokenPipe)?);
        let stderr = BufReader::new(cmd.stderr.take().ok_or(super::Error::BrokenPipe)?);

        let mut output = vec![];

        let thread = thread::spawn(move || {
            stderr.lines().for_each(|line| {
                eprintln!("{}", line.unwrap());
            });
        });

        for line in stdout.lines() {
            let line = line.unwrap();
            println!("{line}");
            output.push(line);
        }

        thread.join().unwrap();
        cmd.wait()?;

        Ok(output)
    }

    pub fn parse_exec_time(output: &[String], year: u16, day: Day) -> super::Timing {
        let mut timings = super::Timing {
            year,
            day,
            parse: None,
            part_1: None,
            part_2: None,
            total_nanos: 0_f64,
        };

        output
            .iter()
            .filter_map(|l| {
                if !l.contains(" samples)") {
                    return None;
                }

                let Some((timing_str, nanos)) = parse_time(l) else {
                    eprintln!("Could not parse timings from line: {l}");
                    return None;
                };

                let part = l.split(':').next()?;
                Some((part, timing_str, nanos))
            })
            .for_each(|(part, timing_str, nanos)| {
                if part.contains("Parse") {
                    timings.parse = Some(timing_str.into());
                } else if part.contains("Part 1") {
                    timings.part_1 = Some(timing_str.into());
                } else if part.contains("Part 2") {
                    timings.part_2 = Some(timing_str.into());
                }

                timings.total_nanos += nanos;
            });

        timings
    }

    fn parse_to_float(s: &str, postfix: &str) -> Option<f64> {
        s.split(postfix).next()?.parse().ok()
    }

    fn parse_time(line: &str) -> Option<(&str, f64)> {
        // for possible time formats, see: https://github.com/rust-lang/rust/blob/1.64.0/library/core/src/time.rs#L1176-L1200
        let str_timing = line
            .split(" samples)")
            .next()?
            .split('(')
            .next_back()?
            .split('@')
            .next()?
            .trim();

        let parsed_timing = match str_timing {
            s if s.contains("ns") => s.split("ns").next()?.parse::<f64>().ok(),
            s if s.contains("µs") => parse_to_float(s, "µs").map(|x| x * 1000_f64),
            s if s.contains("ms") => parse_to_float(s, "ms").map(|x| x * 1_000_000_f64),
            s => parse_to_float(s, "s").map(|x| x * 1_000_000_000_f64),
        }?;

        Some((str_timing, parsed_timing))
    }

    /// copied from: https://github.com/rust-lang/rust/blob/1.64.0/library/std/src/macros.rs#L328-L333
    #[cfg(all(test, feature = "test_lib"))]
    macro_rules! assert_approx_eq {
        ($a:expr, $b:expr) => {{
            let (a, b) = (&$a, &$b);
            assert!(
                (*a - *b).abs() < 1.0e-6,
                "{} is not approximately equal to {}",
                *a,
                *b
            );
        }};
    }

    #[cfg(all(test, feature = "test_lib"))]
    mod tests {
        use super::parse_exec_time;

        use crate::day;

        #[test]
        fn parses_execution_times() {
            let res = parse_exec_time(
                &[
                    "Parser: (74.13µs @ 1000 samples)".into(),
                    "Part 1: 0 (74.13ns @ 100000 samples)".into(),
                    "Part 2: 10 (74.13ms @ 99999 samples)".into(),
                    "".into(),
                ],
                2026,
                day!(1),
            );
            assert_approx_eq!(res.total_nanos, 74204204.13_f64);
            assert_eq!(res.parse.unwrap(), "74.13µs");
            assert_eq!(res.part_1.unwrap(), "74.13ns");
            assert_eq!(res.part_2.unwrap(), "74.13ms");
        }

        #[test]
        fn parses_with_patterns_in_input() {
            let res = parse_exec_time(
                &[
                    "Part 1: @ @ @ ( ) ms (2s @ 5 samples)".into(),
                    "Part 2: 10s (100ms @ 1 samples)".into(),
                    "".into(),
                ],
                2026,
                day!(1),
            );
            assert_approx_eq!(res.total_nanos, 2100000000_f64);
            assert_eq!(res.part_1.unwrap(), "2s");
            assert_eq!(res.part_2.unwrap(), "100ms");
        }

        #[test]
        fn parses_missing_parts() {
            let res = parse_exec_time(
                &[
                    "Parser: ✖        ".into(),
                    "Part 1: ✖        ".into(),
                    "Part 2: ✖        ".into(),
                    "".into(),
                ],
                2026,
                day!(1),
            );
            assert_approx_eq!(res.total_nanos, 0_f64);
            assert!(res.parse.is_none());
            assert!(res.part_1.is_none());
            assert!(res.part_2.is_none());
        }
    }
}
