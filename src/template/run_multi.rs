use std::io;

use crate::template::{ANSI_BOLD, ANSI_RESET, Day};

pub fn run_multi(year: u16, days_to_run: &[Day], is_release: bool) {
    let mut need_space = false;

    for &day in days_to_run {
        if need_space {
            println!();
        }
        need_space = true;

        println!("{ANSI_BOLD}{year} Day {day}{ANSI_RESET}");
        println!("------------");

        let output = child_commands::run_solution(year, day, is_release).unwrap();

        if output.is_empty() {
            println!("Not solved.");
        }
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
/// This module encapsulates invoking these binaries.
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
    pub fn run_solution(year: u16, day: Day, is_release: bool) -> Result<Vec<String>, Error> {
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
}
