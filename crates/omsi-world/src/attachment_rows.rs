//! Which spline a `[splineAttachement]` row follows.

use omsi_map::{MapSpline, SplineAttachment};

/// The index in `splines`, its tile's, of the spline row record `att` follows. None for an index
/// of -1, which names no spline (left behind, it seems, when the spline was deleted), and for one
/// past the last: the row has no place then, and OMSI 2 does not show it. Taken for 0, St-Servan's
/// row 148347 stood in the road on an unrelated bit of kerb (#3782).
pub(crate) fn row_spline(att: &SplineAttachment, splines: &[MapSpline]) -> Option<usize> {
    // negative values are ignored as we use the usize type (unsigned)
    usize::try_from(att.spline_index)
        .ok()
        // we also exclude too high spline indexes to avoid unexisting spline objects placement
        .filter(|&si| si < splines.len())
}

#[cfg(test)]
mod tests {
    use crate::map_index::{row_starts_before_its_spline, tile_row_objects};
    use glam::DVec2;
    use omsi_map::{MapSpline, SplineAttachment};

    /// Two straight splines of 50 m heading north, unconnected, 100 m apart.
    fn splines() -> Vec<MapSpline> {
        [(1, 0.0), (2, 100.0)]
            .map(|(id, x)| MapSpline {
                file: "road.sli".into(),
                id,
                pos: [x, 0.0, 4.0],
                length: 50.0,
                ..Default::default()
            })
            .to_vec()
    }

    /// An object every 10 m from 5 m on: five of them on a 50 m spline.
    fn row(spline_index: i32, repeater: Option<(usize, usize)>) -> SplineAttachment {
        SplineAttachment {
            file: "bollard.sco".into(),
            id: 7,
            spline_index,
            offset: [0.0, 0.0, 5.0],
            interval: 10.0,
            range: 200.0,
            repeater,
            ..Default::default()
        }
    }

    fn placed_on(att: &SplineAttachment) -> Vec<(usize, f64)> {
        tile_row_objects(att, &splines(), DVec2::ZERO, None)
            .into_iter()
            .map(|(si, o)| (si, o.pose.pos.x))
            .collect()
    }

    /// St-Servan's row 148347 (`Leclerc_Borne.sco`, tile -5,24) has the index -1: it stood on
    /// the tile's first spline, a bit of kerb in the middle of an avenue (#3782).
    #[test]
    fn a_row_without_a_spline_is_not_placed() {
        assert!(placed_on(&row(-1, None)).is_empty());
        assert!(placed_on(&row(-1, Some((0, 0)))).is_empty(), "a repeater");
        assert!(!row_starts_before_its_spline(&row(-1, None), &splines()));
    }

    #[test]
    fn a_row_on_a_spline_past_the_tile_s_last_is_not_placed() {
        assert!(placed_on(&row(2, None)).is_empty());
        assert!(!row_starts_before_its_spline(&row(2, None), &splines()));
    }

    #[test]
    fn a_row_stands_on_the_spline_it_names() {
        assert_eq!(placed_on(&row(0, None)), vec![(0, 0.0); 5]);
        assert_eq!(placed_on(&row(1, None)), vec![(1, 100.0); 5]);
    }
}
