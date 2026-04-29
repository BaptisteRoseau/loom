mod cli;
#[allow(clippy::module_inception)]
mod config;
mod defaults;
mod error;
mod file;

pub mod providers;

pub use config::Config;
