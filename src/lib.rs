//! # Kshetra — Temporal Geography Engine
//!
//! Kshetra (Sanskrit: क्षेत्र — field, domain) is a spatiotemporal database
//! where every query is `(latitude, longitude, time) → state`.
//!
//! Named from the Bhagavad Gita's opening: *"dharma-kṣetre kuru-kṣetre"* —
//! on the field of dharma. Kshetra is not just a place. It is a place where
//! what happens matters. The field is aware of its own history.
//!
//! ## Data Layers
//!
//! Each layer represents a dimension of the field at a given point in time:
//!
//! - **Terrain** — elevation, tectonic position, sea level
//! - **Hydrology** — rivers, lakes, coastlines, glaciation
//! - **Climate** — temperature, precipitation, atmospheric composition
//! - **Geology** — rock type, mineral deposits, soil composition
//! - **Vegetation** — plant cover, biome classification, agriculture
//! - **Settlement** — structures, roads, population density
//! - **Political** — borders, territories, trade routes
//!
//! ## Integration
//!
//! Every AGNOS science crate feeds into kshetra:
//! - **khanij** → geology layers
//! - **badal** → climate layers
//! - **vanaspati** → vegetation layers
//! - **jantu** → fauna layers
//! - **sangha** → settlement/society layers
//! - **itihas** → historical event layers
//! - **falak** → celestial/sky layers
//! - **prakash** → light condition layers

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::panic)]
#![warn(missing_docs)]

mod coordinate;
mod temporal;
mod layer;
mod query;
mod error;

pub use coordinate::*;
pub use temporal::*;
pub use layer::*;
pub use query::*;
pub use error::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coordinate_serde_roundtrip() {
        let coord = Coordinate::new(41.9028, 12.4964); // Rome
        let json = serde_json::to_string(&coord).unwrap();
        let back: Coordinate = serde_json::from_str(&json).unwrap();
        assert_eq!(coord, back);
    }

    #[test]
    fn test_temporal_point_ordering() {
        let ancient = TemporalPoint::bce(3000);
        let modern = TemporalPoint::ce(2026);
        assert!(ancient < modern);
    }

    #[test]
    fn test_query_construction() {
        let query = SpatioTemporalQuery::new(
            Coordinate::new(41.9028, 12.4964),
            TemporalPoint::bce(44),
        );
        assert_eq!(query.coordinate().lat(), 41.9028);
    }

    #[test]
    fn test_confidence_level() {
        let high = Confidence::Archaeological;
        let low = Confidence::Speculative;
        assert!(high > low);
    }

    #[test]
    fn test_layer_type_serde_roundtrip() {
        let layer = LayerType::Terrain;
        let json = serde_json::to_string(&layer).unwrap();
        let back: LayerType = serde_json::from_str(&json).unwrap();
        assert_eq!(layer, back);
    }
}
