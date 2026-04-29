//! Data layers — dimensions of the field at a point in time.

use serde::{Deserialize, Serialize};

/// The type of data layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LayerType {
    /// Elevation, tectonic plate position, sea level.
    Terrain,
    /// Rivers, lakes, coastlines, glaciation.
    Hydrology,
    /// Temperature, precipitation, atmospheric composition.
    Climate,
    /// Rock type, mineral deposits, soil composition.
    Geology,
    /// Plant cover, biome classification, agriculture.
    Vegetation,
    /// Fauna presence, migration patterns, domestication.
    Fauna,
    /// Buildings, roads, population density, infrastructure.
    Settlement,
    /// Borders, territories, trade routes, governance.
    Political,
    /// Celestial positions — sun, moon, stars, planets.
    Celestial,
    /// Light conditions — sun angle, atmospheric scattering.
    Light,
}

/// Confidence level for a data point — how certain we are.
///
/// The time machine must always communicate what is data,
/// what is inference, and what is imagination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Confidence {
    /// Pure speculation — no supporting data.
    Speculative,
    /// AI inference from indirect evidence.
    Inferred,
    /// Extrapolated from nearby data points (spatial or temporal).
    Extrapolated,
    /// Based on historical textual sources.
    Documentary,
    /// Based on archaeological or geological evidence.
    Archaeological,
    /// Directly measured or observed (modern era).
    Measured,
}

/// A data point at a specific layer — the value plus its confidence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerData<T> {
    /// The actual data value.
    pub value: T,
    /// How confident we are in this data.
    pub confidence: Confidence,
    /// Source attribution — where this data comes from.
    pub source: Option<String>,
}

impl<T> LayerData<T> {
    /// Create a new layer data point.
    #[must_use]
    pub fn new(value: T, confidence: Confidence) -> Self {
        Self {
            value,
            confidence,
            source: None,
        }
    }

    /// Add source attribution.
    #[must_use]
    pub fn with_source(mut self, source: &str) -> Self {
        self.source = Some(source.to_string());
        self
    }
}
