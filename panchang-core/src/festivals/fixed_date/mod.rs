mod christmas;
mod gandhi_jayanthi;
mod india_independence_day;
mod india_republic_day;
mod may_day;
mod new_year_day;

use chrono::NaiveDate;

use super::output_structure::FestivalDetails;

pub(super) struct FixedDateFestival {
    pub(super) name: &'static str,
    description: &'static str,
    month: u32,
    day: u32,
}

impl FixedDateFestival {
    pub(super) fn for_year(&self, year: i32) -> FestivalDetails {
        let date = NaiveDate::from_ymd_opt(year, self.month, self.day).unwrap();
        let month_day = date.format("%B %-d");
        let observance_date = date.format("%Y-%m-%d").to_string();
        let calculation = format!(
            "Observed on {month_day} every year in the Gregorian calendar. The local observance date is {observance_date}."
        );
        FestivalDetails {
            name: self.name.to_owned(),
            description: self.description.to_owned(),
            date: observance_date,
            sampradaya: None,
            calculation,
        }
    }
}

pub(super) const FIXED_DATE_FESTIVALS: [FixedDateFestival; 6] = [
    new_year_day::FESTIVAL,
    india_republic_day::FESTIVAL,
    may_day::FESTIVAL,
    india_independence_day::FESTIVAL,
    gandhi_jayanthi::FESTIVAL,
    christmas::FESTIVAL,
];
