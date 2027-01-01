use std::fmt::Write;

use chrono::{Datelike, NaiveDate, TimeDelta, TimeZone, Weekday};
use chrono_tz::{Tz, UTC};

use crate::panchang::format_time::{datetime_to_jd, jd_to_datetime};
use crate::panchang::masa_at;
use crate::panchang::output_structure::Location;
use crate::panchang::util::{norm, solve};
use crate::swe_wrapper::{SE_MOON, get_moon_ephemeris, get_sun_ephemeris, rise_set};

use super::astronomy::{format_event, start_of_local_day, sunrise_on};
use super::output_structure::FestivalDetails;

#[cfg(test)]
mod tests;

pub(super) const NAME: &str = "Sankatahara Chathurthi";

const CHATHURTHI_START: f64 = 216.0;
const CHATHURTHI_END: f64 = 228.0;
const YEAR_PADDING_DAYS: f64 = 3.0;
const MOONRISE_SEARCH_STEP_DAYS: f64 = 0.5;
const MONTH_NAMES: [&str; 12] = [
    "Vikata",
    "Ekadanta",
    "Krishnapingala",
    "Gajanana",
    "Heramba",
    "Vighnaraja",
    "Vakratunda",
    "Ganadhipa",
    "Akhuratha",
    "Lambodara",
    "Dwijapriya",
    "Bhalachandra",
];

struct Chathurthi {
    start: f64,
    end: f64,
}

struct CandidateDay {
    date: NaiveDate,
    moonrises: Vec<f64>,
}

/// Calculates all observances whose selected local date falls in the requested year.
pub(super) fn calculate(year: i32, location: &Location, timezone: Tz) -> Vec<FestivalDetails> {
    // Pad the UTC bounds to cover local offsets and complete tithis across New Year.
    let start = datetime_to_jd(UTC.with_ymd_and_hms(year, 1, 1, 0, 0, 0).unwrap());
    let end = datetime_to_jd(UTC.with_ymd_and_hms(year + 1, 1, 1, 0, 0, 0).unwrap());
    chathurthi_intervals(start - YEAR_PADDING_DAYS, end + YEAR_PADDING_DAYS)
        .into_iter()
        .filter_map(|tithi| tithi.occurrence(year, location, timezone))
        .collect()
}

/// Finds complete Chathurthi intervals by solving for the 216° and 228° Moon–Sun angle crossings.
fn chathurthi_intervals(start: f64, end: f64) -> Vec<Chathurthi> {
    let phase = |instant| norm(get_moon_ephemeris(instant) - get_sun_ephemeris(instant));
    let mut intervals = Vec::new();
    let mut before = phase(start);
    let mut left = start;
    let mut tithi_start = None;

    while left < end {
        let right = (left + 1.0).min(end);
        let after = phase(right);

        // Neither threshold can be crossed during the 360° wrap in a one-day sample.
        let crossing = |target| {
            if after == target {
                right
            } else {
                solve(phase, target, left, right)
            }
        };
        if before < CHATHURTHI_START && CHATHURTHI_START <= after {
            tithi_start = Some(crossing(CHATHURTHI_START));
        }
        if before < CHATHURTHI_END
            && CHATHURTHI_END <= after
            && let Some(start) = tithi_start.take()
        {
            intervals.push(Chathurthi {
                start,
                end: crossing(CHATHURTHI_END),
            });
        }
        left = right;
        before = after;
    }
    intervals
}

impl Chathurthi {
    /// Collects the sunrise-to-sunrise days that overlap this tithi and the moonrises on those days.
    fn candidate_days(&self, location: &Location, timezone: Tz) -> Option<Vec<CandidateDay>> {
        let date = jd_to_datetime(self.start, timezone).date_naive();
        let mut sunrise = sunrise_on(date, location, timezone)?;
        if self.start < sunrise {
            let previous =
                (start_of_local_day(date, timezone)? - TimeDelta::seconds(1)).date_naive();
            sunrise = sunrise_on(previous, location, timezone)?;
        }

        let mut days = Vec::new();
        while sunrise < self.end {
            let date = jd_to_datetime(sunrise, timezone).date_naive();
            let next_sunrise = sunrise_on(date.succ_opt()?, location, timezone)?;
            if next_sunrise <= sunrise {
                return None;
            }
            let mut moonrises = Vec::new();
            let mut search_from = sunrise;
            while search_from < next_sunrise {
                let instant = rise_set(search_from, SE_MOON, false, location.lat, location.lon);
                if !(search_from..next_sunrise).contains(&instant) {
                    break;
                }
                moonrises.push(instant);
                search_from = instant + MOONRISE_SEARCH_STEP_DAYS;
            }
            days.push(CandidateDay { date, moonrises });
            sunrise = next_sunrise;
        }
        Some(days)
    }

    /// Selects the earliest qualifying moonrise day or falls back to the last candidate day.
    /// Returns the reason alongside the selected day.
    fn select_day<'a>(&self, days: &'a [CandidateDay]) -> Option<(&'a CandidateDay, &'static str)> {
        let mut qualifying = days.iter().filter(|day| {
            day.moonrises
                .iter()
                .any(|rise| (self.start..self.end).contains(rise))
        });
        match (qualifying.next(), qualifying.next()) {
            (Some(day), Some(_)) => Some((
                day,
                "Chathurthi covers multiple moonrises. The earliest qualifying day is selected.",
            )),
            (Some(day), None) => Some((day, "Chathurthi covers the moonrise on this day.")),
            (None, _) => Some((
                days.last()?,
                "Chathurthi covers no candidate moonrise. The last candidate day is selected.",
            )),
        }
    }

    /// Builds the named entry and its calculation details if the selected date is in the requested year.
    fn occurrence(&self, year: i32, location: &Location, timezone: Tz) -> Option<FestivalDetails> {
        let days = self.candidate_days(location, timezone)?;
        let (selected, reason) = self.select_day(&days)?;
        if selected.date.year() != year {
            return None;
        }

        let name = match masa_at(self.start) {
            Some(month) if month.is_adhika => format!("Vibhuvana {NAME}"),
            Some(month) => format!("{} {NAME}", MONTH_NAMES[(month.id - 1) as usize]),
            None => NAME.to_owned(),
        };
        let mut description =
            "A monthly Ganesha observance on Krishna Paksha Chathurthi.".to_owned();
        if selected.date.weekday() == Weekday::Tue {
            description.push_str(" This Tuesday observance carries the Angaraki designation.");
        }

        let date = selected.date.format("%Y-%m-%d").to_string();
        let mut calculation = format!(
            "Chathurthi begins: {}\nChathurthi ends: {}\n",
            format_event(self.start, timezone),
            format_event(self.end, timezone),
        );
        for day in days {
            if day.moonrises.is_empty() {
                writeln!(calculation, "Moonrise for {}: Absent", day.date).unwrap();
            }
            for instant in day.moonrises {
                let moonrise = format_event(instant, timezone);
                writeln!(calculation, "Moonrise for {}: {moonrise}", day.date).unwrap();
            }
        }
        write!(calculation, "Selected {date}. {reason}").unwrap();

        Some(FestivalDetails {
            name,
            description,
            date,
            sampradaya: None,
            calculation,
        })
    }
}
