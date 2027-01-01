use super::*;
use crate::festivals::{calculate_festivals_by_name, output_structure::FestivalsResult};

const HYDERABAD: Location = Location {
    lat: 17.385044,
    lon: 78.486671,
};

struct TestCase {
    date: &'static str,
    name: &'static str,
    start: &'static str,
    end: &'static str,
    moonrises: &'static [&'static str],
    reason: &'static str,
}

fn hyderabad(year: i32) -> FestivalsResult {
    calculate_festivals_by_name(
        year,
        HYDERABAD.lat,
        HYDERABAD.lon,
        chrono_tz::Asia::Kolkata,
        NAME,
    )
}

fn assert_occurrence<'a>(result: &'a FestivalsResult, case: &TestCase) -> &'a FestivalDetails {
    let occurrence = result
        .festivals
        .iter()
        .find(|item| item.date == case.date)
        .unwrap_or_else(|| panic!("Missing occurrence on {} in {result:#?}", case.date));
    assert_eq!(occurrence.name, case.name);
    assert!(occurrence.sampradaya.is_none());

    let lines: Vec<_> = occurrence.calculation.lines().collect();
    assert_eq!(lines.len(), case.moonrises.len() + 3, "{lines:?}");
    assert!(
        lines[0].starts_with(&format!("Chathurthi begins: {}", case.start)),
        "{lines:?}"
    );
    assert!(
        lines[1].starts_with(&format!("Chathurthi ends: {}", case.end)),
        "{lines:?}"
    );
    for (actual, expected) in lines[2..lines.len() - 1].iter().zip(case.moonrises) {
        assert!(
            actual.starts_with(expected),
            "Expected {expected}, got {actual}"
        );
    }
    assert_eq!(
        lines[lines.len() - 1],
        format!("Selected {}. {}", case.date, case.reason)
    );
    occurrence
}

const ONE_MOONRISE: &str = "Chathurthi covers the moonrise on this day.";
const MULTIPLE_MOONRISES: &str =
    "Chathurthi covers multiple moonrises. The earliest qualifying day is selected.";
const NO_MOONRISE: &str =
    "Chathurthi covers no candidate moonrise. The last candidate day is selected.";

#[test]
fn hyderabad_moonrise_decision_cases() {
    let result = hyderabad(2027);
    let cases = [
        TestCase {
            date: "2027-01-25",
            name: "Lambodara Sankatahara Chathurthi",
            start: "2027-01-25 08:11",
            end: "2027-01-26 06:01",
            moonrises: &["Moonrise for 2027-01-25: 2027-01-25 21:10"],
            reason: ONE_MOONRISE,
        },
        TestCase {
            date: "2027-02-24",
            name: "Dwijapriya Sankatahara Chathurthi",
            start: "2027-02-23 21:49",
            end: "2027-02-24 20:41",
            moonrises: &[
                "Moonrise for 2027-02-23: 2027-02-23 20:45",
                "Moonrise for 2027-02-24: 2027-02-24 21:41",
            ],
            reason: NO_MOONRISE,
        },
        TestCase {
            date: "2027-04-24",
            name: "Vikata Sankatahara Chathurthi",
            start: "2027-04-24 04:21",
            end: "2027-04-25 05:42",
            moonrises: &[
                "Moonrise for 2027-04-23: 2027-04-23 20:53",
                "Moonrise for 2027-04-24: 2027-04-24 21:47",
            ],
            reason: ONE_MOONRISE,
        },
        TestCase {
            date: "2027-05-23",
            name: "Ekadanta Sankatahara Chathurthi",
            start: "2027-05-23 20:42",
            end: "2027-05-24 22:59",
            moonrises: &[
                "Moonrise for 2027-05-23: 2027-05-23 21:20",
                "Moonrise for 2027-05-24: 2027-05-24 22:07",
            ],
            reason: MULTIPLE_MOONRISES,
        },
    ];
    for case in cases {
        assert_occurrence(&result, &case);
    }
}

#[test]
fn adhika_jyeshtha_has_a_separate_occurrence() {
    let result = hyderabad(2026);
    assert_occurrence(
        &result,
        &TestCase {
            date: "2026-06-04",
            name: "Vibhuvana Sankatahara Chathurthi",
            start: "2026-06-03 21:22",
            end: "2026-06-04 23:31",
            moonrises: &[
                "Moonrise for 2026-06-03: 2026-06-03 21:19",
                "Moonrise for 2026-06-04: 2026-06-04 22:04",
            ],
            reason: ONE_MOONRISE,
        },
    );
    assert_occurrence(
        &result,
        &TestCase {
            date: "2026-07-03",
            name: "Krishnapingala Sankatahara Chathurthi",
            start: "2026-07-03 11:21",
            end: "2026-07-04 12:40",
            moonrises: &[
                "Moonrise for 2026-07-03: 2026-07-03 21:27",
                "Moonrise for 2026-07-04: 2026-07-04 22:06",
            ],
            reason: ONE_MOONRISE,
        },
    );
    assert_eq!(result.festivals.len(), 13);
}

#[test]
fn year_filter_uses_the_observance_date() {
    let cases = [
        (
            2013,
            2012,
            TestCase {
                date: "2013-01-01",
                name: "Akhuratha Sankatahara Chathurthi",
                start: "2012-12-31 21:04",
                end: "2013-01-01 22:00",
                moonrises: &[
                    "Moonrise for 2012-12-31: 2012-12-31 20:28",
                    "Moonrise for 2013-01-01: 2013-01-01 21:20",
                ],
                reason: ONE_MOONRISE,
            },
        ),
        (
            2050,
            2051,
            TestCase {
                date: "2050-12-31",
                name: "Akhuratha Sankatahara Chathurthi",
                start: "2050-12-31 11:52",
                end: "2051-01-01 13:25",
                moonrises: &[
                    "Moonrise for 2050-12-31: 2050-12-31 20:47",
                    "Moonrise for 2051-01-01: 2051-01-01 21:37",
                ],
                reason: ONE_MOONRISE,
            },
        ),
    ];

    for (observance_year, other_year, case) in cases {
        assert_occurrence(&hyderabad(observance_year), &case);
        assert!(hyderabad(other_year).festivals.iter().all(|item| {
            !item
                .calculation
                .contains(&format!("Chathurthi begins: {}", case.start))
        }));
    }
}

#[test]
fn helsinki_moonrise_after_midnight_belongs_to_previous_panchang_day() {
    let location = Location {
        lat: 60.1699,
        lon: 24.9384,
    };
    let timezone = chrono_tz::Europe::Helsinki;
    let result = calculate_festivals_by_name(2027, location.lat, location.lon, timezone, NAME);
    let occurrence = assert_occurrence(
        &result,
        &TestCase {
            date: "2027-06-22",
            name: "Krishnapingala Sankatahara Chathurthi",
            start: "2027-06-22 10:38",
            end: "2027-06-23 13:13",
            moonrises: &[
                "Moonrise for 2027-06-22: 2027-06-23 00:28",
                "Moonrise for 2027-06-23: 2027-06-24 00:39",
            ],
            reason: ONE_MOONRISE,
        },
    );
    let next_day = NaiveDate::from_ymd_opt(2027, 6, 23).unwrap();
    let sunrise = sunrise_on(next_day, &location, timezone).unwrap();
    assert_eq!(
        format_event(sunrise, timezone),
        "2027-06-23 04:06 (Europe/Helsinki)"
    );
    assert!(occurrence.description.contains("Angaraki"));
}

#[test]
fn moonrise_search_at_66_degrees_discards_rises_after_sunrise() {
    let result =
        calculate_festivals_by_name(2027, 66.0, 24.5637, chrono_tz::Europe::Helsinki, NAME);
    assert_occurrence(
        &result,
        &TestCase {
            date: "2027-12-16",
            name: "Akhuratha Sankatahara Chathurthi",
            start: "2027-12-16 09:52",
            end: "2027-12-17 07:05",
            moonrises: &[
                "Moonrise for 2027-12-15: 2027-12-15 15:46",
                "Moonrise for 2027-12-16: 2027-12-16 17:48",
            ],
            reason: ONE_MOONRISE,
        },
    );
}

#[test]
fn moonrise_at_the_start_qualifies_and_at_the_end_does_not() {
    let tithi = Chathurthi {
        start: 10.0,
        end: 11.0,
    };
    let first = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let last = first.succ_opt().unwrap();
    let days = [
        CandidateDay {
            date: first,
            moonrises: vec![tithi.start],
        },
        CandidateDay {
            date: last,
            moonrises: vec![tithi.end],
        },
    ];
    let (selected, reason) = tithi.select_day(&days).unwrap();
    assert_eq!(selected.date, first);
    assert_eq!(reason, ONE_MOONRISE);
}

#[test]
fn a_day_without_moonrise_can_still_be_the_fallback_day() {
    let tithi = Chathurthi {
        start: 10.0,
        end: 11.0,
    };
    let first = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let last = first.succ_opt().unwrap();
    let days = [
        CandidateDay {
            date: first,
            moonrises: vec![9.8],
        },
        CandidateDay {
            date: last,
            moonrises: Vec::new(),
        },
    ];
    let (selected, reason) = tithi.select_day(&days).unwrap();
    assert_eq!(selected.date, last);
    assert_eq!(reason, NO_MOONRISE);
}
