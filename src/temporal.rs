//! Temporal primitives — points and ranges in deep time.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// A point in time that can represent deep history.
///
/// Uses a signed year system: negative = BCE, positive = CE.
/// This handles everything from geological time to the present.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemporalPoint {
    /// Year (negative = BCE, positive = CE). No year 0.
    year: i64,
    /// Optional month (1-12).
    month: Option<u8>,
    /// Optional day (1-31).
    day: Option<u8>,
}

impl TemporalPoint {
    /// Create a CE (Common Era) date.
    #[must_use]
    pub fn ce(year: i64) -> Self {
        Self { year, month: None, day: None }
    }

    /// Create a BCE (Before Common Era) date.
    /// Stored as negative year internally.
    #[must_use]
    pub fn bce(year: i64) -> Self {
        Self { year: -year, month: None, day: None }
    }

    /// Create a date with month precision.
    #[must_use]
    pub fn with_month(mut self, month: u8) -> Self {
        self.month = Some(month);
        self
    }

    /// Create a date with day precision.
    #[must_use]
    pub fn with_day(mut self, day: u8) -> Self {
        self.day = Some(day);
        self
    }

    /// Deep time — millions of years ago.
    #[must_use]
    pub fn mya(millions: i64) -> Self {
        Self { year: -millions * 1_000_000, month: None, day: None }
    }

    /// The year value (negative = BCE).
    #[must_use]
    pub fn year(&self) -> i64 {
        self.year
    }

    /// Whether this point is in the past relative to now.
    #[must_use]
    pub fn is_past(&self) -> bool {
        self.year < 2026
    }

    /// Whether this point is in the future relative to now.
    #[must_use]
    pub fn is_future(&self) -> bool {
        self.year > 2026
    }
}

impl PartialOrd for TemporalPoint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TemporalPoint {
    fn cmp(&self, other: &Self) -> Ordering {
        self.year.cmp(&other.year)
            .then_with(|| self.month.cmp(&other.month))
            .then_with(|| self.day.cmp(&other.day))
    }
}

/// A range of time.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TemporalRange {
    /// Start of the range (inclusive).
    pub start: TemporalPoint,
    /// End of the range (inclusive).
    pub end: TemporalPoint,
}

impl TemporalRange {
    /// Create a temporal range.
    #[must_use]
    pub fn new(start: TemporalPoint, end: TemporalPoint) -> Self {
        Self { start, end }
    }

    /// Whether a point falls within this range.
    #[must_use]
    pub fn contains(&self, point: &TemporalPoint) -> bool {
        point >= &self.start && point <= &self.end
    }
}
