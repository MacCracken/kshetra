# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-04-03

### Added
- Initial scaffold
- `Coordinate` — WGS84 geographic coordinates with haversine distance
- `TemporalPoint` — deep time points (BCE/CE/MYA) with ordering
- `TemporalRange` — time ranges with containment checks
- `LayerType` — 10 data layer types (terrain, hydrology, climate, geology, vegetation, fauna, settlement, political, celestial, light)
- `Confidence` — 6-level confidence classification (speculative through measured)
- `LayerData<T>` — generic data container with confidence and source attribution
- `SpatioTemporalQuery` — core query type: (coordinate, time) -> layers
- `KshetraError` — error types for invalid coordinates, missing data, out-of-range temporal points
- Feature gates: geology, climate, vegetation, settlement, political, hydrology
- Serde roundtrip tests for all core types
- Source citations in `docs/sources.md`
