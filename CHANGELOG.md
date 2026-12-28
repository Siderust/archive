# Changelog

All notable changes to this project are documented in this file.

The format is based on Keep a Changelog, and this project uses Semantic Versioning.

## [Unreleased]

## [0.3.2] - 2026-12-28
### Fix
- **data**: refresh bundled IERS/USNO snapshot (finals2000A.all)

## [0.3.1] - 2026-12-21
### Fix
- **data**: refresh bundled IERS/USNO snapshot (finals2000A.all)

## [0.3.0] - 2026-12-20
### BREAKING CHANGE
- Public quantity fields now use qtty 0.10. Consumers exchanging typed quantities must align their qtty dependency.

### Feat
- **data**: expose borrowed offline time tables and check firmware profiles (#16)
- **data**: expose borrowed offline time tables and check firmware profiles

### Fix
- **ci**: replay prepared releases before the publication tag exists (#18)
- **ci**: replay prepared releases before the publication tag exists
- **ci**: run pinned release tooling on Ubuntu 24.04
- **release**: remove duplicate test fixture tail
- **release**: correct release rehearsal metadata

## [0.2.4] - 2026-12-07

### Changed
- Refreshed the bundled IERS/USNO snapshot.
  - `finals2000A.all`

## [0.2.3] - 2026-11-30

### Changed
- Refreshed the bundled IERS/USNO snapshot.
  - `finals2000A.all`

## [0.2.2] - 2026-11-23

### Changed
- Refreshed the bundled IERS/USNO snapshot.
  - `finals2000A.all`

## [0.2.1] - 2026-11-16

### Changed
- Refreshed the bundled IERS/USNO snapshot.
  - `finals2000A.all`

## [0.2.0] - 2026-11-13

### Added
- Optional `elp-compact` feature for embedded, checked Earth-centered lunar
  positions over 2020–2050, with independent geocentric and topocentric
  validation against DE440s.
- Optional `vsop-compact` feature for allocation-free, embedded VSOP87E Sun
  and planetary positions over 2020–2050, with DE440s validation and size
  measurements for desktop and ESP32 builds.
- Checked compact position functions reject non-finite or out-of-range TDB
  Julian dates. The direct body functions remain available for unchecked use.

### Fixed
- Restore the all-features docs.rs build with the supported rustdoc feature gate.
- Publish from annotated version tags and resume partial releases using the same tag.
- Run scheduled data-only patch releases through the same validation and publication
  workflow, with an atomic push of the update commit and tag.
- Retry transient IERS/USNO download failures and retain the committed provenance when scientific data are unchanged.

### Changed
- Include the IERS/USNO snapshot updates merged on main since the 0.1.5 release.

## [0.1.5] - 2026-09-29

### Added
- Genuine `no_std` + `alloc` support via `default-features = false`.
- Explicit `std` feature (enabled by default); `fetch` now requires `std`.
- CI coverage for `cargo check --no-default-features` and the
  `thumbv7em-none-eabihf` target, including scientific-data feature combinations.

### Changed
- Dependencies (`qtty`, `chrono`, `serde`, `toml`, `sha2`) use
  `default-features = false` with only the features this crate needs.
- `ArchiveError`, `TimeDataError`, `ManifestError`, and `ChecksumMismatch`
  implement `core::error::Error` (including `no_std`); I/O error variants and
  `From<std::io::Error>` remain gated behind `std`, with `source()` preserved.
- `chrono/clock` is enabled only by `fetch` (`Utc::now` is fetch-only); plain
  `chrono/std` stays under `std`.
- Default features are now `["std"]` (previously empty). Domain features remain
  opt-in.

## [0.1.4] - 2026-06-21

### Changed
- cargo update

## [0.1.3] - 2026-06-01

### Changed
- Refreshed IERS/USNO time-data snapshot:
  - `UTC-TAI.history`
  - `deltat.data`
  - `deltat.preds`
  - `finals2000A.all`
- Regenerated bundled time-data snapshot in `src/time/bundled/snapshot.rs`.

## [0.1.2] - 2026-05-30

### Added
- lagrange generator

## [0.1.1] - 2026-05-30

### Changed
- Bind vsop lagrange points

## [0.1.0] - 2026-05-30

### Added
- Initial `siderust-archive` crate.
- TOML manifest model and archive validator.
- BSD-3-Clause licensing.
- IERS/USNO time-data runtime fetch support behind `fetch`.
- Bundled time-data snapshot support.
- Dataset-family manifests for VSOP87, ELP2000, nutation, JPL kernels, Lagrange kernels, gravity, atmosphere, frames, constants, and Pluto.
