//! Geographic coordinates.

use serde::{Deserialize, Serialize};

/// A geographic coordinate (WGS84).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinate {
    lat: f64,
    lon: f64,
}

impl Coordinate {
    /// Create a new coordinate.
    ///
    /// Latitude: -90.0 to 90.0 (south to north)
    /// Longitude: -180.0 to 180.0 (west to east)
    #[must_use]
    pub fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }

    /// Latitude in degrees.
    #[must_use]
    pub fn lat(&self) -> f64 {
        self.lat
    }

    /// Longitude in degrees.
    #[must_use]
    pub fn lon(&self) -> f64 {
        self.lon
    }

    /// Haversine distance to another coordinate in meters.
    ///
    /// # Source
    /// Sinnott, R.W. "Virtues of the Haversine." *Sky and Telescope* 68,
    /// no. 2 (1984): 159.
    ///
    /// Uses mean Earth radius of 6,371,000 m per IUGG.
    #[must_use]
    pub fn distance_to(&self, other: &Coordinate) -> f64 {
        let r = 6_371_000.0; // Earth radius in meters
        let d_lat = (other.lat - self.lat).to_radians();
        let d_lon = (other.lon - self.lon).to_radians();
        let a = (d_lat / 2.0).sin().powi(2)
            + self.lat.to_radians().cos()
                * other.lat.to_radians().cos()
                * (d_lon / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().asin();
        r * c
    }
}
