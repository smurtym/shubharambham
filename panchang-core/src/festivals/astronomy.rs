use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::{GapInfo, Tz};

use crate::panchang::format_time::{datetime_to_jd, jd_to_datetime};
use crate::panchang::output_structure::Location;
use crate::swe_wrapper::{SE_SUN, rise_set};

/// Returns local midnight or the first valid instant after a time-zone gap at midnight.
pub(super) fn start_of_local_day(date: NaiveDate, timezone: Tz) -> Option<DateTime<Tz>> {
    let midnight = date.and_time(NaiveTime::MIN);
    timezone
        .from_local_datetime(&midnight)
        .earliest()
        .or_else(|| GapInfo::new(&midnight, &timezone)?.end)
}

/// Finds the next sunrise from the start of the local day and checks that it falls on that day.
pub(super) fn sunrise_on(date: NaiveDate, location: &Location, timezone: Tz) -> Option<f64> {
    let morning = start_of_local_day(date, timezone)?;
    let start = datetime_to_jd(morning);
    let sunrise = rise_set(start, SE_SUN, false, location.lat, location.lon);
    (sunrise.is_finite()
        && sunrise >= start
        && jd_to_datetime(sunrise, timezone).date_naive() == morning.date_naive())
    .then_some(sunrise)
}

/// Formats a Julian instant in local time, rounded to the nearest minute, with its time zone name.
pub(super) fn format_event(instant: f64, timezone: Tz) -> String {
    let local_time = jd_to_datetime(instant, timezone) + TimeDelta::seconds(30);
    format!(
        "{} ({})",
        local_time.format("%Y-%m-%d %H:%M"),
        timezone.name()
    )
}
