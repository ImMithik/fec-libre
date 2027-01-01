// SPDX-License-Identifier: CECILL-2.1
//! Local FEC text and XML checks. This prototype does not certify fiscal conformity.
mod accounting;
mod analyzer;
mod input;
mod model;
mod profiles;
mod text;
mod values;
mod xml;
pub use analyzer::{analyze, analyze_path};
pub use model::{
    AccountingSummary, Diagnostic, Encoding, Options, Profile, Report, Severity, Status, Totals,
};

#[cfg(feature = "desktop")]
pub mod desktop;
