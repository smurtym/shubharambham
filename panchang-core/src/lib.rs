mod panchang;
mod swe_wrapper;
pub mod eclipse;
pub mod festivals;
pub use crate::panchang::calculate_panchang_data;
pub use crate::panchang::PanchangData;

pub use crate::panchang::main1;

pub use crate::eclipse::calculate_eclipse;
pub use crate::festivals::{calculate_festivals, calculate_festivals_by_name};
