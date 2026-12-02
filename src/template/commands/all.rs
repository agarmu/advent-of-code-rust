use crate::template::{all_days, run_multi::run_multi};

pub fn handle(year: u16, is_release: bool) {
    run_multi(year, &all_days(year).collect::<Vec<_>>(), is_release, false);
}
