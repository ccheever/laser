pub fn observations() {
    use crate::{engine::Reading::*, geometry::Frame};
    use serde_json::json;
    let c = CORPORA[2];
    let bare = Some(Frame::new([1, 2, 3, 4], [5, 6], None));
    let inline = |pieces| {
        Some(Frame {
            pieces: Some(pieces),
            ..bare.clone().unwrap()
        })
    };
    let want = vec![inline(vec![[0, 0, 10, 20]]), bare.clone()];
    let expected = Expected::Frames(want.clone());
    let held = Expected::Digest(frames_digest(c, "a", &want));
    let missing = vec![inline(vec![]), bare.clone()];
    let cases = [
        Frames(want.clone()),
        Frames(vec![None, bare.clone()]),
        Frames(missing.clone()),
        Frames(vec![inline(vec![]), None]),
        Fragments { node: 1, count: 3 },
        Refused("GridTrackLimit".into()),
        Trapped("lost".into()),
    ];
    for expected in [
        expected,
        held,
        Expected::Digest(frames_digest(c, "a", &missing)),
    ] {
        for reading in &cases {
            let (tag, node, n, got, reason) = match reading {
                Frames(g) => (0, 0, 0, crate::tape(g), ""),
                Fragments { node, count } => (1, *node, *count, vec![], ""),
                Refused(s) => (2, 0, 0, vec![], s.as_str()),
                Trapped(s) => (3, 0, 0, vec![], s.as_str()),
            };
            let (orig, key) = match &expected {
                Expected::Frames(f) => (crate::tape(f), ""),
                Expected::Digest(d) => (vec![], d.as_str()),
            };
            let outcome = Outcome::from_reading(c, "a", &expected, reading.clone());
            let err = scored(c, "a", &expected, reading.clone())
                .err()
                .unwrap_or_default();
            println!(
                "{}",
                json!([
                    "score",
                    tag,
                    node,
                    n,
                    orig,
                    key,
                    got,
                    reason,
                    outcome.index(),
                    outcome.row(),
                    err
                ])
            );
        }
    }
}
