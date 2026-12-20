// SPDX-License-Identifier: BSD-3-Clause
#![cfg(feature = "bundled-time")]

use siderust_archive::offline::{bundled_delta_t, snapshot::*, DeltaTError, DeltaTView};

#[test]
fn rejects_ambiguous_tables() {
    for points in [
        &[][..],
        &[(1., 2.), (1., 3.)],
        &[(1., 2.), (0., 3.)],
        &[(1., 2.), (f64::INFINITY, 3.)],
        &[(1., f64::NAN)],
        &[(2., 3.)],
    ] {
        assert_eq!(
            DeltaTView::new(points, 1.).unwrap_err(),
            DeltaTError::InvalidTable
        );
    }
}

#[test]
fn exact_rows_do_not_borrow_adjacent_predictions() {
    let points = [(1., 10.), (3., 20.), (4., 30.)];
    let view = DeltaTView::new(&points, 3.).unwrap();
    assert!(core::ptr::eq(view.points(), &points[..]));
    for (i, row) in points.iter().enumerate() {
        assert_eq!(view.bracket(row.0), Ok(&points[i..=i]));
    }
    assert_eq!(view.bracket(3.5), Ok(&points[1..]));
    for epoch in [1_f64.next_down(), 4_f64.next_up()] {
        assert_eq!(view.bracket(epoch), Err(DeltaTError::OutsideCoverage));
    }
    for epoch in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(view.bracket(epoch), Err(DeltaTError::NonFiniteEpoch));
    }
}

#[test]
fn compiled_rows_match_declared_coverage() {
    let view = bundled_delta_t();
    DeltaTView::new(view.points(), view.observed_end_mjd()).unwrap();
    assert_eq!(view.points()[0].0, MODERN_DELTA_T_START_MJD);
    assert_eq!(view.points().last().unwrap().0, MODERN_DELTA_T_END_MJD);
    assert_eq!(UTC_TAI_SEGMENTS[0].start_mjd, UTC_TAI_HISTORY_START_MJD);
    assert!(UTC_TAI_SEGMENTS
        .windows(2)
        .all(|p| p[0].end_mjd == Some(p[1].start_mjd)));
}

#[test]
fn snapshot_hashes_match_the_archived_sources() {
    let header = include_str!("../src/time/bundled/snapshot.rs");
    let provenance = include_str!("../src/time/eop/raw/time_data.provenance.toml");
    for (key, label, bytes) in [
        (
            "utc_tai",
            "UTC-TAI history",
            &include_bytes!("../src/time/eop/raw/UTC-TAI.history")[..],
        ),
        (
            "delta_t_observed",
            "ΔT observed",
            include_bytes!("../src/time/eop/raw/deltat.data"),
        ),
        (
            "delta_t_predictions",
            "ΔT predictions",
            include_bytes!("../src/time/eop/raw/deltat.preds"),
        ),
    ] {
        let hash = siderust_archive::checksum::sha256_hex(bytes);
        assert!(header
            .lines()
            .any(|line| line.contains(label) && line.ends_with(&hash)));
        assert!(provenance.contains(&format!(r#"{key}_sha256 = "{hash}""#)));
    }
}

#[cfg(feature = "time")]
#[test]
fn owned_bundle_borrows_the_same_values() {
    let bundle = siderust_archive::time::bundled::bundled_time_data();
    let view = bundle.delta_t_view().unwrap();
    assert!(core::ptr::eq(view.points(), bundle.modern_delta_t_points()));
    assert_eq!(view.points(), bundled_delta_t().points());
    assert_eq!(
        view.observed_end_mjd(),
        bundled_delta_t().observed_end_mjd()
    );
}
