// SPDX-License-Identifier: BSD-3-Clause

//! Borrowed time tables. This module uses only core and the generated snapshot.
//! No EOP, interpolation, extrapolation or implicit pre-1961 correction.

/// Generated UTC–TAI segments and modern ΔT samples with their source URLs.
#[path = "time/bundled/snapshot.rs"]
pub mod snapshot;

/// ΔT table validation and coverage errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeltaTError {
    /// Empty, non-finite, duplicated or unsorted data, or missing observed cutoff.
    InvalidTable,
    /// The requested MJD was NaN or infinite.
    NonFiniteEpoch,
    /// The requested MJD was outside the closed sample interval.
    OutsideCoverage,
}

/// A strictly increasing slice of (MJD, ΔT in seconds) with an inclusive
/// last observed sample. Later rows are predictions.
#[derive(Clone, Copy, Debug)]
pub struct DeltaTView<'a> {
    points: &'a [(f64, f64)],
    observed_end_mjd: f64,
}

impl<'a> DeltaTView<'a> {
    /// Validate caller storage once, without copying it.
    pub fn new(points: &'a [(f64, f64)], observed_end_mjd: f64) -> Result<Self, DeltaTError> {
        if points
            .iter()
            .any(|(mjd, seconds)| !mjd.is_finite() || !seconds.is_finite())
            || points.windows(2).any(|pair| pair[0].0 >= pair[1].0)
            || !points.iter().any(|p| p.0 == observed_end_mjd)
        {
            return Err(DeltaTError::InvalidTable);
        }
        Ok(Self {
            points,
            observed_end_mjd,
        })
    }

    /// All samples in chronological order.
    pub fn points(self) -> &'a [(f64, f64)] {
        self.points
    }

    /// Inclusive MJD of the last observed row.
    pub fn observed_end_mjd(self) -> f64 {
        self.observed_end_mjd
    }

    /// Return one row for an exact epoch or both surrounding rows otherwise.
    /// A bracket includes predictions if its final MJD exceeds the observed cutoff.
    pub fn bracket(self, mjd: f64) -> Result<&'a [(f64, f64)], DeltaTError> {
        if !mjd.is_finite() {
            return Err(DeltaTError::NonFiniteEpoch);
        }
        let i = self.points.partition_point(|p| p.0 < mjd);
        match self.points.get(i) {
            Some(p) if p.0 == mjd => Ok(&self.points[i..=i]),
            Some(_) if i > 0 => Ok(&self.points[i - 1..=i]),
            _ => Err(DeltaTError::OutsideCoverage),
        }
    }
}

/// Borrow the generated snapshot in constant time. Its invariants are checked
/// against the generated rows in the bundled-time tests.
pub const fn bundled_delta_t() -> DeltaTView<'static> {
    DeltaTView {
        points: &snapshot::MODERN_DELTA_T_POINTS,
        observed_end_mjd: snapshot::MODERN_DELTA_T_OBSERVED_END_MJD,
    }
}

impl core::fmt::Display for DeltaTError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::InvalidTable => "invalid ΔT rows or observed cutoff",
            Self::NonFiniteEpoch => "ΔT lookup requires a finite MJD",
            Self::OutsideCoverage => "MJD outside ΔT sample coverage",
        })
    }
}

impl core::error::Error for DeltaTError {}
