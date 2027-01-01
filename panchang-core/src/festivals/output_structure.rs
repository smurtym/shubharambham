use crate::panchang::output_structure::Location;

#[derive(Debug, serde::Serialize)]
pub struct FestivalsResult {
    pub year: i32,
    pub location: Location,
    pub timezone: String,
    pub festivals: Vec<FestivalDetails>,
}

#[derive(Debug, serde::Serialize)]
pub struct FestivalDetails {
    pub name: String,
    pub description: String,
    pub date: String,
    pub sampradaya: Option<String>,
    pub calculation: String,
}
