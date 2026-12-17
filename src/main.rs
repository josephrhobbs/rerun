// Copyright (c) 2026- Joseph Hobbs
//! Rerun
//!
//! Main executable for Rerun.

use colored::*;

const VERSION: &str = include_str!("../VERSION");

fn main() {
    println!(
        "{}\n\nversion {}\ncoming soon!",
        "rerun".bold().bright_white(),
        VERSION
    );
}
