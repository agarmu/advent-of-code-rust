use advent_of_code::template::commands::{all, download, read, scaffold, solve, time};
use args::{AppArguments, parse};

#[cfg(feature = "today")]
use advent_of_code::template::Day;
#[cfg(feature = "today")]
use std::process;

mod args {
    use advent_of_code::template::{AOC_YEAR, Day, FIRST_YEAR, last_day};
    use std::process;

    pub enum AppArguments {
        Download {
            year: u16,
            day: Day,
        },
        Read {
            year: u16,
            day: Day,
        },
        Scaffold {
            year: u16,
            day: Day,
            download: bool,
            overwrite: bool,
        },
        Solve {
            year: u16,
            day: Day,
            release: bool,
            dhat: bool,
            submit: Option<u8>,
        },
        All {
            year: u16,
            release: bool,
        },
        Time {
            year: u16,
            all: bool,
            day: Option<Day>,
            store: bool,
        },
        #[cfg(feature = "today")]
        Today,
    }

    fn parse_year(args: &mut pico_args::Arguments) -> Result<u16, Box<dyn std::error::Error>> {
        let year = args
            .opt_value_from_str("--year")?
            .or(AOC_YEAR)
            .ok_or("no year given: pass `--year <YYYY>` or set `AOC_YEAR`")?;
        if year < FIRST_YEAR {
            return Err(format!("expecting a year from {FIRST_YEAR} onwards").into());
        }
        Ok(year)
    }

    fn check_day(year: u16, day: Day) -> Result<Day, Box<dyn std::error::Error>> {
        if day <= last_day(year) {
            Ok(day)
        } else {
            Err(format!(
                "expecting a day number between 1 and {} for {year}",
                last_day(year).as_u8()
            )
            .into())
        }
    }

    pub fn parse() -> Result<AppArguments, Box<dyn std::error::Error>> {
        let mut args = pico_args::Arguments::from_env();

        let subcommand = args.subcommand()?;
        #[cfg(feature = "today")]
        if subcommand.as_deref() == Some("today") {
            return Ok(AppArguments::Today);
        }
        let year = parse_year(&mut args)?;

        let app_args = match subcommand.as_deref() {
            Some("all") => AppArguments::All {
                year,
                release: args.contains("--release"),
            },
            Some("time") => {
                let all = args.contains("--all");
                let store = args.contains("--store");

                AppArguments::Time {
                    year,
                    all,
                    day: args
                        .opt_free_from_str()?
                        .map(|day| check_day(year, day))
                        .transpose()?,
                    store,
                }
            }
            Some("download") => AppArguments::Download {
                year,
                day: check_day(year, args.free_from_str()?)?,
            },
            Some("read") => AppArguments::Read {
                year,
                day: check_day(year, args.free_from_str()?)?,
            },
            Some("scaffold") => AppArguments::Scaffold {
                year,
                download: args.contains("--download"),
                overwrite: args.contains("--overwrite"),
                day: check_day(year, args.free_from_str()?)?,
            },
            Some("solve") => AppArguments::Solve {
                year,
                release: args.contains("--release"),
                submit: args.opt_value_from_str("--submit")?,
                dhat: args.contains("--dhat"),
                day: check_day(year, args.free_from_str()?)?,
            },
            Some(x) => {
                eprintln!("Unknown command: {x}");
                process::exit(1);
            }
            None => {
                eprintln!("No command specified.");
                process::exit(1);
            }
        };

        let remaining = args.finish();
        if !remaining.is_empty() {
            eprintln!("Warning: unknown argument(s): {remaining:?}.");
        }

        Ok(app_args)
    }
}

fn main() {
    match parse() {
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
        Ok(args) => match args {
            AppArguments::All { year, release } => all::handle(year, release),
            AppArguments::Time {
                year,
                day,
                all,
                store,
            } => time::handle(year, day, all, store),
            AppArguments::Download { year, day } => download::handle(year, day),
            AppArguments::Read { year, day } => read::handle(year, day),
            AppArguments::Scaffold {
                year,
                day,
                download,
                overwrite,
            } => {
                scaffold::handle(year, day, overwrite);
                if download {
                    download::handle(year, day);
                }
            }
            AppArguments::Solve {
                year,
                day,
                release,
                dhat,
                submit,
            } => solve::handle(year, day, release, dhat, submit),
            #[cfg(feature = "today")]
            AppArguments::Today => {
                match Day::today() {
                    Some((year, day)) => {
                        scaffold::handle(year, day, false);
                        download::handle(year, day);
                        read::handle(year, day)
                    }
                    None => {
                        eprintln!(
                            "`today` command can only be run during the days of advent. \
                            Please use `scaffold` with a specific day."
                        );
                        process::exit(1)
                    }
                };
            }
        },
    };
}
