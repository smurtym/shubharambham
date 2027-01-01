use chrono_tz::Tz;
use panchang_core::festivals::output_structure::FestivalsResult;
use panchang_core::festivals::{calculate_festivals, calculate_festivals_by_name};

const YEAR: i32 = 2027;
const LATITUDE: f64 = 28.6139;
const LONGITUDE: f64 = 77.2090;
const TIMEZONE: Tz = chrono_tz::Asia::Kolkata;
const FESTIVAL_NAME: Option<&str> = Some("Sankatahara Chathurthi"); // None lists all enabled festivals.

fn main() {
    let result = match FESTIVAL_NAME {
        Some(name) => calculate_festivals_by_name(YEAR, LATITUDE, LONGITUDE, TIMEZONE, name),
        None => calculate_festivals(YEAR, LATITUDE, LONGITUDE, TIMEZONE),
    };
    print_festivals(&result);
}

fn print_festivals(result: &FestivalsResult) {
    println!("Festivals for {}", result.year);
    println!(
        "Location  {}, {} ({})",
        result.location.lat, result.location.lon, result.timezone
    );

    if result.festivals.is_empty() {
        println!("\nNo festival occurrences found.");
        return;
    }

    for festival in &result.festivals {
        println!("\n{}  {}", festival.date, festival.name);
        println!("  {}", festival.description);
        if let Some(sampradaya) = &festival.sampradaya {
            println!("  Sampradaya  {sampradaya}");
        }
        println!("  Calculation");
        for line in festival.calculation.lines() {
            println!("    {line}");
        }
    }
}
