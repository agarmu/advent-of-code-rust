/// Module that updates the readme me with timing information.
/// The approach taken is similar to how `aoc-readme-stars` handles this.
use std::{fs, io};

use crate::template::get_path_for_solution;
use crate::template::timings::Timings;

static MARKER: &str = "<!--- benchmarking table --->";

#[allow(dead_code)]
#[derive(Debug)]
pub enum Error {
    Parser(String),
    IO(io::Error),
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::IO(e)
    }
}

pub struct TablePosition {
    pos_start: usize,
    pos_end: usize,
}

fn locate_table(readme: &str) -> Result<TablePosition, Error> {
    let matches: Vec<_> = readme.match_indices(MARKER).collect();

    if matches.len() > 2 {
        return Err(Error::Parser(
            "{}: too many occurences of marker in README.".into(),
        ));
    }

    let pos_start = matches
        .first()
        .map(|m| m.0)
        .ok_or_else(|| Error::Parser("Could not find table start position.".into()))?;

    let pos_end = matches
        .last()
        .map(|m| m.0 + m.1.len())
        .ok_or_else(|| Error::Parser("Could not find table end position.".into()))?;

    Ok(TablePosition { pos_start, pos_end })
}

fn construct_table(prefix: &str, timings: Timings, total_millis: f64) -> String {
    let header = format!("{prefix} Benchmarks");

    let mut lines: Vec<String> = vec![MARKER.into(), header];

    let mut data = timings.data;
    data.sort_unstable_by_key(|t| (t.year, t.day));

    for chunk in data.chunk_by(|a, b| a.year == b.year) {
        let year = chunk[0].year;
        let year_millis = chunk.iter().map(|t| t.total_nanos).sum::<f64>() / 1_000_000_f64;

        lines.push(String::new());
        lines.push("<details>".into());
        lines.push(format!(
            "<summary>{year} (Total: {year_millis:.2}ms)</summary>"
        ));
        lines.push(String::new());
        lines.push("| Day | Parse | Part 1 | Part 2 |".into());
        lines.push("| :---: | :---: | :---: | :---:  |".into());

        for timing in chunk {
            lines.push(format!(
                "| [Day {}]({}) | `{}` | `{}` | `{}` |",
                timing.day.as_u8(),
                get_path_for_solution(year, timing.day),
                timing.parse.as_deref().unwrap_or("-"),
                timing.part_1.as_deref().unwrap_or("-"),
                timing.part_2.as_deref().unwrap_or("-")
            ));
        }

        lines.push(String::new());
        lines.push("</details>".into());
    }

    lines.push(String::new());
    lines.push(format!("**Overall total: {total_millis:.2}ms**"));
    lines.push(MARKER.into());

    lines.join("\n")
}

fn update_content(s: &mut String, timings: Timings, total_millis: f64) -> Result<(), Error> {
    let positions = locate_table(s)?;
    let table = construct_table("##", timings, total_millis);
    s.replace_range(positions.pos_start..positions.pos_end, &table);
    Ok(())
}

pub fn update(timings: Timings) -> Result<(), Error> {
    let path = "README.md";
    let mut readme = String::from_utf8_lossy(&fs::read(path)?).to_string();
    let total_millis = timings.total_millis();
    update_content(&mut readme, timings, total_millis)?;
    fs::write(path, &readme)?;
    Ok(())
}

#[cfg(all(test, feature = "test_lib"))]
mod tests {
    use super::{MARKER, update_content};
    use crate::{day, template::timings::Timing, template::timings::Timings};

    fn get_mock_timings() -> Timings {
        Timings {
            data: vec![
                Timing {
                    year: 2026,
                    day: day!(1),
                    parse: None,
                    part_1: Some("10ms".into()),
                    part_2: Some("20ms".into()),
                    total_nanos: 3e+10,
                },
                Timing {
                    year: 2026,
                    day: day!(2),
                    parse: None,
                    part_1: Some("30ms".into()),
                    part_2: Some("40ms".into()),
                    total_nanos: 7e+10,
                },
                Timing {
                    year: 2025,
                    day: day!(4),
                    parse: None,
                    part_1: Some("40ms".into()),
                    part_2: Some("50ms".into()),
                    total_nanos: 9e+10,
                },
            ],
        }
    }

    #[test]
    #[should_panic]
    fn errors_if_marker_not_present() {
        let mut s = "# readme".to_string();
        update_content(&mut s, get_mock_timings(), 190.0).unwrap();
    }

    #[test]
    #[should_panic]
    fn errors_if_too_many_markers_present() {
        let mut s = format!("{} {} {}", MARKER, MARKER, MARKER);
        update_content(&mut s, get_mock_timings(), 190.0).unwrap();
    }

    #[test]
    fn updates_empty_benchmarks() {
        let mut s = format!("foo\nbar\n{}{}\nbaz", MARKER, MARKER);
        update_content(&mut s, get_mock_timings(), 190.0).unwrap();
        assert!(s.contains("## Benchmarks"));
    }

    #[test]
    fn updates_existing_benchmarks() {
        let mut s = format!("foo\nbar\n{}{}\nbaz", MARKER, MARKER);
        update_content(&mut s, get_mock_timings(), 190.0).unwrap();
        update_content(&mut s, get_mock_timings(), 190.0).unwrap();
        assert_eq!(s.matches(MARKER).collect::<Vec<&str>>().len(), 2);
        assert_eq!(s.matches("## Benchmarks").collect::<Vec<&str>>().len(), 1);
    }

    #[test]
    fn format_benchmarks() {
        let mut s = format!("foo\nbar\n{}\n{}\nbaz", MARKER, MARKER);
        update_content(&mut s, get_mock_timings(), 190.0).unwrap();
        let expected = [
            "foo",
            "bar",
            "<!--- benchmarking table --->",
            "## Benchmarks",
            "",
            "<details>",
            "<summary>2025 (Total: 90000.00ms)</summary>",
            "",
            "| Day | Parse | Part 1 | Part 2 |",
            "| :---: | :---: | :---: | :---:  |",
            "| [Day 4](./src/solutions/2025/04.rs) | `-` | `40ms` | `50ms` |",
            "",
            "</details>",
            "",
            "<details>",
            "<summary>2026 (Total: 100000.00ms)</summary>",
            "",
            "| Day | Parse | Part 1 | Part 2 |",
            "| :---: | :---: | :---: | :---:  |",
            "| [Day 1](./src/solutions/2026/01.rs) | `-` | `10ms` | `20ms` |",
            "| [Day 2](./src/solutions/2026/02.rs) | `-` | `30ms` | `40ms` |",
            "",
            "</details>",
            "",
            "**Overall total: 190.00ms**",
            "<!--- benchmarking table --->",
            "baz",
        ]
        .join("\n");
        assert_eq!(s, expected);
    }
}
