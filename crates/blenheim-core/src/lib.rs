//! Blenheim Pro core.
//!
//! The Rust launcher starts an official Ungoogled Chromium build for Windows
//! x64 or Linux x86_64. This crate downloads, checks, stages, and rolls back
//! that engine. The launcher does not use Google services or Microsoft WebView2.

#![deny(unsafe_code)]

pub mod app;
pub mod blocking;
pub mod bookmarks;
pub mod brave;
pub mod checksum;
pub mod clearfeed;
pub mod cli;
pub mod control;
pub mod diagnostics;
pub mod engine;
pub mod extid;
pub mod extkeys;
pub mod extmigrate;
pub mod fetch;
pub mod guide;
pub mod icon;
pub mod install;
pub mod linux;
pub mod migrate;
pub mod paths;
pub mod peicon;
pub mod privacy;
pub mod process;
pub mod rebrand;
pub mod releases;
pub mod search;
pub mod settings;
pub mod shield;
pub mod theme_catalog;
pub mod themes;
pub mod updates;
pub mod util;
pub mod version;

#[cfg(windows)]
#[allow(unsafe_code)]
pub mod winicon;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CHANNEL: &str = "beta";
