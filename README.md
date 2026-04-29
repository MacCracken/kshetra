# Kshetra

**Kshetra** (Sanskrit: क्षेत्र — field, domain) — a temporal geography engine for [AGNOS](https://github.com/MacCracken/agnosticos).

> *"dharma-kṣetre kuru-kṣetre"* — on the field of dharma, on the field of Kuru.
> — Bhagavad Gita 1.1

A spatiotemporal database where every query is `(latitude, longitude, time) -> state`. Earth with memory.

## What It Does

Given a coordinate and a point in time — from 4.5 billion years ago to the present — kshetra returns the state of that location across multiple data layers:

- **Terrain** — elevation, tectonic position, sea level
- **Hydrology** — rivers, lakes, coastlines, glaciation
- **Climate** — temperature, precipitation, atmospheric composition
- **Geology** — rock type, mineral deposits, soil composition
- **Vegetation** — plant cover, biome classification, agriculture
- **Settlement** — structures, roads, population density
- **Political** — borders, territories, trade routes

Every data point carries a **confidence level** — measured, archaeological, documentary, extrapolated, inferred, or speculative. The user always knows what is data and what is imagination.

## Usage

```rust
use kshetra::{Coordinate, TemporalPoint, SpatioTemporalQuery};

// Rome, March 15, 44 BCE
let query = SpatioTemporalQuery::new(
    Coordinate::new(41.9028, 12.4964),
    TemporalPoint::bce(44).with_month(3).with_day(15),
);
```

## Features

- `geology` — geological layer support
- `climate` — climate layer support
- `vegetation` — vegetation layer support
- `settlement` — settlement layer support
- `political` — political layer support
- `hydrology` — hydrology layer support
- `full` — all layers

## License

GPL-3.0-only. See [LICENSE](LICENSE).
