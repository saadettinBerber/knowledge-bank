use std::{collections::BTreeMap, f64::consts::PI};

const RING_GAP: f64 = 170.0;

/// The first node in the centre, then rings of 6, 12, 18 ... nodes; each ring is sorted by id
/// so siblings sit together. Rounding is Python's (half to even), as in render.py.
pub fn concentric<'a>(ordered: &[&'a str]) -> BTreeMap<&'a str, (i64, i64)> {
    let mut positions = BTreeMap::new();
    let (mut start, mut ring) = (0, 0);
    while start < ordered.len() {
        let size = if ring == 0 { 1 } else { 6 * ring };
        let mut members = ordered[start..(start + size).min(ordered.len())].to_vec();
        members.sort();
        let radius = RING_GAP * ring as f64;
        for (i, node) in members.iter().enumerate() {
            let angle = -PI / 2.0 + 2.0 * PI * i as f64 / members.len() as f64;
            let x = (radius * angle.cos()).round_ties_even() as i64;
            let y = (radius * angle.sin()).round_ties_even() as i64;
            positions.insert(*node, (x, y));
        }
        (start, ring) = (start + size, ring + 1);
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_hold_one_then_six_then_twelve_like_render_py() {
        let positions = concentric(&["x", "a", "b", "c", "d", "e", "f", "g"]);
        let python = [
            ("x", (0, 0)),
            ("a", (0, -170)),
            ("b", (147, -85)),
            ("c", (147, 85)),
            ("d", (0, 170)),
            ("e", (-147, 85)),
            ("f", (-147, -85)),
            ("g", (0, -340)),
        ];
        assert_eq!(positions, BTreeMap::from(python));
    }
}
