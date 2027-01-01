use std::collections::HashMap;
use std::sync::LazyLock;

use chrono_tz::Tz;

use crate::panchang::output_structure::Location;
use crate::swe_wrapper::set_ephe_path;

use super::fixed_date::FIXED_DATE_FESTIVALS;
use super::output_structure::{FestivalDetails, FestivalsResult};
use super::sankatahara_chathurthi;

type FestivalCalculator = fn(i32, &Location, Tz) -> Vec<FestivalDetails>;

const RECURRING_FESTIVALS: [(&str, FestivalCalculator); 1] = [(
    sankatahara_chathurthi::NAME,
    sankatahara_chathurthi::calculate,
)];

static FESTIVAL_FLAGS: LazyLock<HashMap<String, bool>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("config.json"))
        .expect("invalid bundled festival configuration")
});

/// Returns all enabled festival occurrences for the requested year and place.
pub fn calculate_festivals(year: i32, lat: f64, lon: f64, timezone: Tz) -> FestivalsResult {
    calculate(year, Location { lat, lon }, timezone, None, &FESTIVAL_FLAGS)
}

/// Returns occurrences of an enabled festival selected by its exact configuration name.
pub fn calculate_festivals_by_name(
    year: i32,
    lat: f64,
    lon: f64,
    timezone: Tz,
    festival_name: &str,
) -> FestivalsResult {
    calculate(
        year,
        Location { lat, lon },
        timezone,
        Some(festival_name),
        &FESTIVAL_FLAGS,
    )
}

fn calculate(
    year: i32,
    location: Location,
    timezone: Tz,
    festival_name: Option<&str>,
    flags: &HashMap<String, bool>,
) -> FestivalsResult {
    assert!(
        (1950..=2100).contains(&year),
        "Festival year must be between 1950 and 2100"
    );
    assert!(
        (-66.0..=66.0).contains(&location.lat),
        "Festival latitude must be between -66 and 66 degrees"
    );
    assert!(
        (-180.0..=180.0).contains(&location.lon),
        "Festival longitude must be between -180 and 180 degrees"
    );

    set_ephe_path();
    let is_selected = |name: &str| {
        festival_name.is_none_or(|selected| name == selected) && flags.get(name) == Some(&true)
    };
    let mut festivals: Vec<_> = FIXED_DATE_FESTIVALS
        .iter()
        .filter(|festival| is_selected(festival.name))
        .map(|festival| festival.for_year(year))
        .collect();

    for (name, calculate_occurrences) in RECURRING_FESTIVALS {
        if is_selected(name) {
            festivals.extend(calculate_occurrences(year, &location, timezone));
        }
    }
    festivals.sort_by(|first, second| first.date.cmp(&second.date));

    FestivalsResult {
        year,
        location,
        timezone: timezone.name().to_owned(),
        festivals,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono_tz::Asia::Kolkata;
    use std::panic::catch_unwind;

    const YEAR: i32 = 2027;
    const LATITUDE: f64 = 17.385044;
    const LONGITUDE: f64 = 78.486671;

    #[test]
    fn invalid_inputs_fail_at_both_entry_points() {
        for (year, lat, lon) in [
            (1949, LATITUDE, LONGITUDE),
            (2101, LATITUDE, LONGITUDE),
            (YEAR, -66.1, LONGITUDE),
            (YEAR, 66.1, LONGITUDE),
            (YEAR, f64::NAN, LONGITUDE),
            (YEAR, LATITUDE, 180.1),
        ] {
            assert!(catch_unwind(|| calculate_festivals(year, lat, lon, Kolkata)).is_err());
            assert!(
                catch_unwind(|| {
                    calculate_festivals_by_name(year, lat, lon, Kolkata, "New Year Day")
                })
                .is_err()
            );
        }
    }

    #[test]
    fn year_and_latitude_bounds_are_inclusive() {
        for (year, lat) in [(1950, -66.0), (2100, 66.0)] {
            let result = calculate_festivals(year, lat, LONGITUDE, Kolkata);
            assert_eq!(result.festivals[0].date, format!("{year}-01-01"));
            assert!(result.festivals.len() > 6);
        }
    }

    #[test]
    fn named_lookup_returns_the_monthly_series_and_all_results_are_sorted() {
        let named = calculate_festivals_by_name(
            YEAR,
            LATITUDE,
            LONGITUDE,
            Kolkata,
            sankatahara_chathurthi::NAME,
        );
        let all = calculate_festivals(YEAR, LATITUDE, LONGITUDE, Kolkata);

        let names: Vec<_> = named
            .festivals
            .iter()
            .map(|item| item.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "Lambodara Sankatahara Chathurthi",
                "Dwijapriya Sankatahara Chathurthi",
                "Bhalachandra Sankatahara Chathurthi",
                "Vikata Sankatahara Chathurthi",
                "Ekadanta Sankatahara Chathurthi",
                "Krishnapingala Sankatahara Chathurthi",
                "Gajanana Sankatahara Chathurthi",
                "Heramba Sankatahara Chathurthi",
                "Vighnaraja Sankatahara Chathurthi",
                "Vakratunda Sankatahara Chathurthi",
                "Ganadhipa Sankatahara Chathurthi",
                "Akhuratha Sankatahara Chathurthi",
            ]
        );
        assert_eq!(all.festivals.len(), named.festivals.len() + 6);
        assert!(
            all.festivals
                .windows(2)
                .all(|pair| pair[0].date <= pair[1].date)
        );
        fn occurrences(result: &FestivalsResult) -> Vec<(&str, &str)> {
            result
                .festivals
                .iter()
                .filter(|item| item.name.ends_with(sankatahara_chathurthi::NAME))
                .map(|item| (item.date.as_str(), item.name.as_str()))
                .collect()
        }
        assert_eq!(occurrences(&all), occurrences(&named));
    }

    #[test]
    fn disabled_or_missing_flag_excludes_the_monthly_series() {
        let mut flags = FESTIVAL_FLAGS.clone();
        for recurring_flag in [Some(false), None] {
            let name = sankatahara_chathurthi::NAME;
            if let Some(value) = recurring_flag {
                flags.insert(name.to_owned(), value);
            } else {
                flags.remove(name);
            }

            let location = || Location {
                lat: LATITUDE,
                lon: LONGITUDE,
            };
            let all = calculate(YEAR, location(), Kolkata, None, &flags);
            let named = calculate(YEAR, location(), Kolkata, Some(name), &flags);
            assert_eq!(all.festivals.len(), 6);
            assert!(all.festivals.iter().all(|item| !item.name.ends_with(name)));
            assert!(named.festivals.is_empty());
        }
    }
}
