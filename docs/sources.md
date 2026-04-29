# Sources & References

## Coordinate Systems
- WGS84 (World Geodetic System 1984). NIMA TR8350.2, Third Edition.
  - Standard coordinate reference system for latitude/longitude
  - Used in: `src/coordinate.rs`

## Haversine Distance
- Sinnott, R.W. "Virtues of the Haversine." *Sky and Telescope* 68, no. 2 (1984): 159.
  - Great-circle distance calculation
  - Used in: `src/coordinate.rs` (`Coordinate::distance_to`)

## Earth Radius
- IUGG (International Union of Geodesy and Geophysics). Mean radius: 6,371,000 m.
  - Used in: `src/coordinate.rs`

## Temporal Data Sources (planned integration)
- Scotese, C.R. "PALEOMAP Project" (2016). Plate tectonics reconstruction.
- GRIP/GISP2 Ice Core Data. Historical climate reconstruction.
- Talbert, R.J.A. *Barrington Atlas of the Greek and Roman World* (2000).
- ORBIS: Stanford Geospatial Network Model of the Roman World.
- Manning, P. *Big Data in History* (2013).

## Confidence Classification
- Based on archaeological and historical methodology standards.
  - Measured: direct observation or instrument data
  - Archaeological: physical evidence (excavation, survey, remote sensing)
  - Documentary: textual primary sources
  - Extrapolated: interpolation from nearby data
  - Inferred: AI/statistical inference from indirect evidence
  - Speculative: no supporting data
