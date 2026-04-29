//! Spatiotemporal queries — the core interface.

use serde::{Deserialize, Serialize};
use crate::{Coordinate, TemporalPoint, LayerType};

/// A query against the temporal geography engine.
///
/// The fundamental operation: given a place and a time, what was there?
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpatioTemporalQuery {
    coordinate: Coordinate,
    time: TemporalPoint,
    layers: Vec<LayerType>,
}

impl SpatioTemporalQuery {
    /// Create a query for all layers at a point in space-time.
    #[must_use]
    pub fn new(coordinate: Coordinate, time: TemporalPoint) -> Self {
        Self {
            coordinate,
            time,
            layers: Vec::new(),
        }
    }

    /// Restrict the query to specific layers.
    #[must_use]
    pub fn with_layers(mut self, layers: Vec<LayerType>) -> Self {
        self.layers = layers;
        self
    }

    /// The geographic coordinate.
    #[must_use]
    pub fn coordinate(&self) -> &Coordinate {
        &self.coordinate
    }

    /// The temporal point.
    #[must_use]
    pub fn time(&self) -> &TemporalPoint {
        &self.time
    }

    /// The requested layers (empty = all).
    #[must_use]
    pub fn layers(&self) -> &[LayerType] {
        &self.layers
    }
}
