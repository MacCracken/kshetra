//! Error types for kshetra.

use thiserror::Error;
use crate::LayerType;

/// Errors that can occur in kshetra operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum KshetraError {
    /// Coordinate out of valid range.
    #[error("invalid coordinate: lat={lat}, lon={lon}")]
    InvalidCoordinate {
        /// Latitude value.
        lat: f64,
        /// Longitude value.
        lon: f64,
    },

    /// No data available for the requested layer at this space-time point.
    #[error("no data for layer {layer:?} at ({lat}, {lon}) @ year {year}")]
    NoData {
        /// Layer type requested.
        layer: LayerType,
        /// Latitude.
        lat: f64,
        /// Longitude.
        lon: f64,
        /// Year.
        year: i64,
    },

    /// Temporal point is beyond the range of available data.
    #[error("temporal point {year} is outside data range [{start}, {end}]")]
    OutOfTemporalRange {
        /// Requested year.
        year: i64,
        /// Earliest available year.
        start: i64,
        /// Latest available year.
        end: i64,
    },
}
