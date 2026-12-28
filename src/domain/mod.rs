//! What the app computes, without any UI: money, the full-to-full ledger,
//! periods, the forecast, the CSV format and the checks of the forms.

pub mod csv;
pub mod forecast;
pub mod format;
pub mod ledger;
pub mod money;
pub mod periods;
pub mod time;
pub mod types;
pub mod validate;

#[cfg(test)]
mod tests;
