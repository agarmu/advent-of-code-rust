use std::{collections::HashMap, env, fs, io, path::PathBuf, time::Duration};
use tinyjson::JsonValue;

use crate::template::Day;

/// Represents benchmark times for a single day.
#[derive(Clone, Debug)]
pub struct Timing {
    pub year: u16,
    pub day: Day,
    pub parse: Option<String>,
    pub part_1: Option<String>,
    pub part_2: Option<String>,
    pub total_nanos: f64,
}

/// Represents benchmark times for a set of days.
/// Can be serialized from / to JSON.
#[derive(Clone, Debug, Default)]
pub struct Timings {
    pub data: Vec<Timing>,
}

impl Timings {
    /// Read the latest criterion results, keeping the README's existing time where there is none.
    pub fn from_criterion(readme: &str) -> io::Result<Self> {
        let existing = existing_timings(readme);
        let data = solved_days()?
            .into_iter()
            .map(|(year, day)| {
                let old = existing.get(&(year, day)).cloned().unwrap_or_default();
                let [parse, part_1, part_2] = [("parse", 0), ("part_1", 1), ("part_2", 2)].map(
                    |(id, i)| match median_nanos(year, day, id) {
                        Some(nanos) => Some((
                            format!("{:.1?}", Duration::from_secs_f64(nanos / 1e9)),
                            nanos,
                        )),
                        None => old[i].clone().map(|s| {
                            let nanos = parse_duration(&s).unwrap_or(0.0);
                            (s, nanos)
                        }),
                    },
                );
                let total_nanos = [&parse, &part_1, &part_2]
                    .into_iter()
                    .flatten()
                    .map(|p| p.1)
                    .sum();
                Timing {
                    year,
                    day,
                    parse: parse.map(|p| p.0),
                    part_1: part_1.map(|p| p.0),
                    part_2: part_2.map(|p| p.0),
                    total_nanos,
                }
            })
            .filter(|t| t.parse.is_some() || t.part_1.is_some() || t.part_2.is_some())
            .collect();
        Ok(Timings { data })
    }

    /// Sum up total duration of timings as millis.
    pub fn total_millis(&self) -> f64 {
        self.data.iter().map(|x| x.total_nanos).sum::<f64>() / 1_000_000_f64
    }
}

fn criterion_dir() -> PathBuf {
    env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| PathBuf::from("target"), PathBuf::from)
        .join("criterion")
}

fn median_nanos(year: u16, day: Day, id: &str) -> Option<f64> {
    let path = criterion_dir()
        .join(format!("{year}-{day}"))
        .join(id)
        .join("new")
        .join("estimates.json");
    let json: JsonValue = fs::read_to_string(path).ok()?.parse().ok()?;
    json["median"]["point_estimate"].get().copied()
}

fn solved_days() -> io::Result<Vec<(u16, Day)>> {
    let mut days = vec![];
    for year_dir in fs::read_dir("src/solutions")? {
        let year_dir = year_dir?;
        let Some(year) = year_dir.file_name().to_str().and_then(|y| y.parse().ok()) else {
            continue;
        };
        for file in fs::read_dir(year_dir.path())? {
            let name = file?.file_name();
            if let Some(day) = name
                .to_str()
                .and_then(|n| n.strip_suffix(".rs"))
                .and_then(|d| d.parse().ok())
            {
                days.push((year, day));
            }
        }
    }
    days.sort_unstable();
    Ok(days)
}

fn parse_duration(s: &str) -> Option<f64> {
    let (num, unit) = s.split_at(s.find(|c: char| !c.is_ascii_digit() && c != '.')?);
    let scale = match unit {
        "ns" => 1.0,
        "µs" => 1e3,
        "ms" => 1e6,
        "s" => 1e9,
        _ => return None,
    };
    Some(num.parse::<f64>().ok()? * scale)
}

/// Times from the README's benchmark table rows, keyed by year and day. `-` cells are `None`.
fn existing_timings(readme: &str) -> HashMap<(u16, Day), [Option<String>; 3]> {
    readme
        .lines()
        .filter_map(|line| {
            let (_, path) = line.split_once("](./src/solutions/")?;
            let (year, rest) = path.split_once('/')?;
            let (day, rest) = rest.split_once(".rs)")?;
            let mut cells = rest
                .split('`')
                .skip(1)
                .step_by(2)
                .map(|c| (c != "-").then(|| c.to_string()));
            Some((
                (year.parse().ok()?, day.parse().ok()?),
                [cells.next()?, cells.next()?, cells.next()?],
            ))
        })
        .collect()
}
