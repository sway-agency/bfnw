mod bench;
mod demo;
mod error;

pub use bench::SignatureBatch;
pub use demo::{DemoLedger, demo_recipient};
pub use error::CoreError;

uniffi::setup_scaffolding!();
