# Festival runner idea

**Status** — Undecided.

Each festival would supply three operations to a shared runner.

1. **Find intervals.** Calculate the periods in which an observance may fall. Include neighboring dates when a tithi can cross the requested year boundary.
2. **Build candidates.** For each interval, gather the local days and the astronomical events needed to decide between them. Keep candidates that miss the primary condition so the selection rule can apply a fallback.
3. **Select an observance.** Apply the festival's rule and record the chosen date and the reason. A festival can choose separate dates for different sampradayas when their rules differ.

The runner would filter by the selected local date after selection. The existing engine would continue to validate inputs, initialize the ephemeris, apply configuration flags, and sort the combined results. [Festival engine](calc_festivals.rs)

## Sample Rust runner

Each festival can supply its own interval and candidate types. The callbacks can capture the year, location, and time zone from the current calculator's arguments. The sample uses a typed `NaiveDate` for the selected date and formats it when building the existing result.

```rust
use chrono::{Datelike, NaiveDate};

use super::output_structure::FestivalDetails;

struct SelectedObservance {
    date: NaiveDate,
    name: String,
    description: String,
    sampradaya: Option<String>,
    calculation: String,
}

fn run_festival<Interval, Candidate>(
    year: i32,
    find_intervals: impl FnOnce() -> Vec<Interval>,
    build_candidates: impl Fn(&Interval) -> Vec<Candidate>,
    select: impl Fn(&Interval, &[Candidate]) -> Vec<SelectedObservance>,
) -> Vec<FestivalDetails> {
    let mut results = Vec::new();

    for interval in find_intervals() {
        let candidates = build_candidates(&interval);
        for observance in select(&interval, &candidates) {
            if observance.date.year() == year {
                results.push(FestivalDetails {
                    date: observance.date.format("%Y-%m-%d").to_string(),
                    name: observance.name,
                    description: observance.description,
                    sampradaya: observance.sampradaya,
                    calculation: observance.calculation,
                });
            }
        }
    }

    results
}
```

## Sankatahara Chathurthi

Find each Krishna Paksha Chathurthi interval. For each interval, gather the local sunrise-to-sunrise days it overlaps and their moonrises. Select the earliest day with a qualifying moonrise, or the last candidate day when none qualifies. The result can record both tithi boundaries and each moonrise used in the decision. [Sankatahara Chathurthi rules](sankatahara_chathurthi/RULES.md)

This sketch shows how the existing calculation could be adapted to the three callbacks.

```rust
run_festival(
    year,
    || find_chathurthi_intervals_for_year(year),
    |interval| chathurthi_candidate_days(interval, location, timezone),
    select_chathurthi_observance,
)
```

## Deepavali

For an Amavasya-based Deepavali example, find the relevant Amavasya interval. For each candidate date, find its local evening window and record how much it overlaps Amavasya. The selection callback would apply the chosen Deepavali convention to those candidates and record the reason. The evening window, tie-break, and any tradition-specific rules are open for review.

```rust
run_festival(
    year,
    || find_deepavali_amavasya_intervals(year),
    |interval| deepavali_evening_candidates(interval, location, timezone),
    select_deepavali_observances,
)
```

Both examples use the same runner. Chathurthi's candidates carry moonrise instants, while the Deepavali example's candidates carry evening windows and their overlap with the tithi.
