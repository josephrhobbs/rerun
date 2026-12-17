// Copyright (c) 2026- Joseph Hobbs
//! Datamonster
//!
//! Parser trait.

/// Input measurements that can be parsed from an input string.
pub trait ParseFromString {
    /// Parse an input string into measurements.
    fn parse(string: String) -> Self;
}
