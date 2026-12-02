//! Helpers for the advent of code day number.
//!
//! # Day range support
//!
//! A [`Day`] is any number between 1 and 25. Since 2025
//! [the number of days of the Advent Of Code changed from 25 to 12](https://adventofcode.com/2025/about#faq_num_days),
//! so the last valid day of an event depends on its year, see [`last_day`].

use std::error::Error;
use std::fmt::Display;
use std::str::FromStr;

#[cfg(feature = "today")]
use chrono::{Datelike, FixedOffset, Utc};

#[cfg(feature = "today")]
const SERVER_UTC_OFFSET: i32 = -5;

/// The default AOC year provided by the environment variable `AOC_YEAR`
/// or [`None`] if the variable is not defined.
pub const AOC_YEAR: Option<u16> = {
    // CONST-HACK: `Option::map` is not const stable yet.
    match option_env!("AOC_YEAR") {
        Some(year) => Some(match u16::from_str_radix(year, 10) {
            Ok(year) => year,
            Err(_) => {
                panic!("the `AOC_YEAR` env variable was expected to contains a valid integer")
            }
        }),
        None => None,
    }
};

pub const FIRST_YEAR: u16 = 2015;

pub const fn last_day(year: u16) -> Day {
    if year < 2025 { Day(25) } else { Day(12) }
}

/// A valid day number of advent.
///
/// See [this module docs][self] for more information.
///
/// # Display
/// This value displays as a two digit number.
///
/// ```
/// # use advent_of_code::Day;
/// let day = Day::new(8).unwrap();
/// assert_eq!(day.to_string(), "08")
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(u8);

impl Day {
    pub const MAX: Self = Self(25);

    /// Creates a [`Day`] from the provided value if it's in the valid range,
    /// returns [`None`] otherwise.
    pub const fn new(day: u8) -> Option<Self> {
        if day == 0 || day > Self::MAX.0 {
            return None;
        }
        Some(Self(day))
    }

    /// Converts the [`Day`] into an [`u8`].
    pub fn as_u8(self) -> u8 {
        self.0
    }

    /// Returns whether the day has a part two in the event of `year`.
    ///
    /// The last day of each Advent Of Code event don't have a part two.
    pub fn has_part_two(self, year: u16) -> bool {
        self != last_day(year)
    }
}

#[cfg(feature = "today")]
impl Day {
    /// Returns the current year and day if it's a Advent Of Code day or [`None`] otherwise.
    ///
    /// See [this module docs][self] for more information.
    pub fn today() -> Option<(u16, Self)> {
        let offset = FixedOffset::east_opt(SERVER_UTC_OFFSET * 3600)?;
        let today = Utc::now().with_timezone(&offset);
        let year = u16::try_from(today.year()).ok()?;
        let day = u8::try_from(today.day()).ok().and_then(Day::new)?;
        (today.month() == 12 && day <= last_day(year)).then_some((year, day))
    }
}

impl Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}", self.0)
    }
}

impl PartialEq<u8> for Day {
    #[inline]
    fn eq(&self, other: &u8) -> bool {
        self.0.eq(other)
    }
}

impl PartialOrd<u8> for Day {
    #[inline]
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other)
    }
}

impl PartialEq<Day> for u8 {
    #[inline]
    fn eq(&self, other: &Day) -> bool {
        self.eq(&other.0)
    }
}

impl PartialOrd<Day> for u8 {
    #[inline]
    fn partial_cmp(&self, other: &Day) -> Option<std::cmp::Ordering> {
        self.partial_cmp(&other.0)
    }
}

/* -------------------------------------------------------------------------- */

impl FromStr for Day {
    type Err = DayFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let day = s.parse().map_err(|_| DayFromStrError)?;
        Self::new(day).ok_or(DayFromStrError)
    }
}

/// An error which can be returned when parsing a [`Day`].
#[derive(Debug)]
pub struct DayFromStrError;

impl Error for DayFromStrError {}

impl Display for DayFromStrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "expecting a day number between 1 and {}", Day::MAX.0)
    }
}

/* -------------------------------------------------------------------------- */

/// An iterator that yields every day of the advent of `year`, from the 1st to the 12th (or 25th before 2025).
pub fn all_days(year: u16) -> AllDays {
    AllDays::new(year)
}

/// An iterator that yields every day of the advent of a year, from the 1st to the 12th (or 25th before 2025).
pub struct AllDays {
    current: u8,
    last: Day,
}

impl AllDays {
    pub fn new(year: u16) -> Self {
        Self {
            current: 1,
            last: last_day(year),
        }
    }
}

impl Iterator for AllDays {
    type Item = Day;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > self.last {
            return None;
        }
        // NOTE: the iterator starts at 1 and we have verified that the value is not above `self.last`.
        let day = Day(self.current);
        self.current += 1;

        Some(day)
    }
}

/* -------------------------------------------------------------------------- */

/// Creates a [`Day`] value in a const context.
#[macro_export]
macro_rules! day {
    ($day:expr) => {
        const {
            $crate::template::Day::new($day)
                .expect("invalid day number, expecting a value between 1 and 25")
        }
    };
}

/* -------------------------------------------------------------------------- */

#[cfg(all(test, feature = "test_lib"))]
mod tests {
    use super::{Day, all_days, last_day};

    #[test]
    fn all_days_iterator() {
        assert_eq!(
            all_days(2024).collect::<Vec<_>>(),
            (1..=25).map(Day).collect::<Vec<_>>()
        );
        assert_eq!(
            all_days(2025).collect::<Vec<_>>(),
            (1..=12).map(Day).collect::<Vec<_>>()
        );
    }

    #[test]
    fn has_part_two() {
        assert!(Day(1).has_part_two(2026));
        assert!(Day(11).has_part_two(2026));
        assert!(!Day(12).has_part_two(2026));
        assert!(Day(12).has_part_two(2024));
        assert!(!last_day(2024).has_part_two(2024));
    }
}

/* -------------------------------------------------------------------------- */
