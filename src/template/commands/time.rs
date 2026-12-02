use crate::template::run_multi::run_multi;
use crate::template::timings::Timings;
use crate::template::{Day, all_days, readme_benchmarks};

pub fn handle(year: u16, day: Option<Day>, run_all: bool, store: bool) {
    let stored_timings = Timings::read_from_file();

    let days_to_run: Vec<Day> = day.map_or_else(
        || {
            all_days(year)
                // when the `--all` flag is not set, filter out days that are fully benched.
                .filter(|day| run_all || !stored_timings.is_day_complete(year, *day))
                .collect()
        },
        |day| vec![day],
    );

    let timings = run_multi(year, &days_to_run, true, true).unwrap();

    if store {
        let merged_timings = stored_timings.merge(&timings);
        merged_timings.store_file().unwrap();

        println!();
        match readme_benchmarks::update(merged_timings) {
            Ok(()) => {
                println!("Stored updated benchmarks.");
            }
            Err(_) => {
                eprintln!("Failed to store updated benchmarks.");
            }
        }
    }
}
