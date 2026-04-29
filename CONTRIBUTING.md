# Contributing to Kshetra

Kshetra is part of the [AGNOS](https://github.com/MacCracken/agnosticos) project.

## Requirements

- Rust 1.89+
- All code must pass `cargo fmt --check`, `cargo clippy --all-features --all-targets -- -D warnings`
- All public types must implement `Serialize` and `Deserialize`
- All public enums must be `#[non_exhaustive]`
- All pure functions must be `#[must_use]`
- Zero `unwrap`/`panic` in library code
- Every data point must carry a confidence level
- Every algorithm/formula/constant must cite its source

## Science Crate Standards

Kshetra is a domain crate. Source citations are mandatory. If you add a formula, algorithm, or constant, cite the paper/textbook/specification it comes from. Update `docs/sources.md`.

## License

By contributing, you agree that your contributions will be licensed under GPL-3.0-only.
