mod k {
    include!("abi/routes.rs");
}
use k::*;
fn main() {
    let mut packet = [
        1u64, 0, 2, 9, 2, 2, 8, 2, 1, 1, 1, 0, 0, 0, 0, 3, 1, 0, 0, 0, 1, 1,
    ];
    let mut rows = [CeRoutesVisit::default(); 3];
    let mut s = [0; 7];
    let mut g = [0; 2];
    let index = |p: &[u64], n, m, l| {
        ce_routes_index(
            true,
            p,
            &[2],
            &mut [0; 2][..m],
            &mut [CeRoutesVisit::default(); 3][..n],
            &mut [0; 7][..l],
        )
        .unwrap()
    };
    for i in 0..22 {
        assert!(!index(&packet[..i], 3, 2, 7))
    }
    for n in 0..4 {
        for m in 0..3 {
            for l in 0..8 {
                assert_eq!(index(&packet, n, m, l), n == 3 && m == 2 && l == 7);
            }
        }
    }
    assert!(ce_routes_index(true, &packet, &[2], &mut g, &mut rows, &mut s).unwrap());
    assert_eq!(s, [3, 1, 8, 0, 0, 0, 0]);
    assert_eq!(g, [0, 1]);
    let first = rows[0];
    assert_eq!(
        (
            first.id,
            first.origin,
            first.order,
            first.group,
            first.route,
            first.column,
            first.stack,
            first.pushed,
            first.presentation
        ),
        (0, 2, 0, 1, 3, 0, 1, 0, 4)
    );
    let detail = rows[1];
    assert_eq!(
        (
            detail.id,
            detail.origin,
            detail.order,
            detail.group,
            detail.route,
            detail.column,
            detail.stack,
            detail.pushed,
            detail.presentation
        ),
        (8, 1, 1, 0, 2, 1, 1, 1, 0)
    );
    let ph = rows[2];
    assert_eq!(
        (
            ph.id,
            ph.origin,
            ph.order,
            ph.group,
            ph.route,
            ph.column,
            ph.stack,
            ph.pushed,
            ph.presentation
        ),
        (1 << 63 | 9, 0, 0, 0, 9, 2, 1, 0, 0)
    );
    let step = |op, id, present, attach, generation, rows: &mut [CeRoutesVisit], s: &mut [u64]| {
        ce_routes_inspector(op, id, 8, 7, 7, present, attach, 2, generation, rows, s).unwrap()
    };
    assert_eq!(step(0, 0, true, true, 5, &mut rows, &mut s[..6]), 0);
    assert_eq!(step(0, 0, true, true, 5, &mut rows[..2], &mut s), 0);
    assert_eq!(step(0, 0, false, true, 5, &mut rows, &mut s), 0);
    assert_eq!(step(0, 0, true, true, 5, &mut rows, &mut s), 1);
    assert_eq!(s, [3, 1, 8, 0, 1, 2, 5]);
    assert_eq!((rows[0].column, rows[0].group), (3, 0));
    for (op, id, generation) in [
        (0, 0, 5),
        (0, 3, 5),
        (1, 3, 5),
        (2, 0, 6),
        (2, 2, 5),
        (3, 0, 5),
    ] {
        assert_eq!(step(op, id, true, true, generation, &mut rows, &mut s), 0);
    }
    assert_eq!(step(0, 0, true, false, 5, &mut rows, &mut s), 1);
    assert_eq!((rows[0].column, rows[0].group), (0, 1));
    assert_eq!(s, [3, 1, 8, 0, 0, 0, 0]);
    assert_eq!(step(1, 0, false, true, 5, &mut rows, &mut s), 0);
    // A stale association may name an absent key below the new first row.
    let mut stale = rows;
    stale[0].id = 1;
    assert_eq!(step(1, 0, true, true, 5, &mut stale, &mut s), 0);
    assert_eq!(step(1, 0, true, true, 5, &mut rows, &mut s), 1);
    assert_eq!(step(2, 0, false, false, 5, &mut rows, &mut s), 1);
    assert_eq!(s, [3, 1, 8, 0, 0, 0, 0]);
    s[1] = 0;
    assert_eq!(step(0, 0, true, true, 5, &mut rows, &mut s), 0);
    assert!(ce_routes_index(false, &packet, &[], &mut g, &mut rows, &mut s).unwrap());
    assert_eq!((s[0], rows[2].origin, rows[2].stack), (3, 0, 0));
    packet[3] = 0;
    assert!(index(&packet, 2, 2, 7));
    assert!(!index(&packet, 1, 2, 7));
    assert!(ce_routes_index(false, &packet, &[], &mut g, &mut rows, &mut s).unwrap());
    assert_eq!(
        (
            s[0],
            s[1],
            rows[0].stack,
            rows[0].presentation,
            rows[0].order,
            rows[1].pushed
        ),
        (2, 0, 0, 1, 1, 0)
    );
    for (start, end) in [(0, 0), (0, 1), (0, 3), (1, 2)] {
        packet[1] = start;
        packet[2] = end;
        assert!(ce_routes_index(true, &packet, &[2], &mut g, &mut rows, &mut s).unwrap());
        assert_eq!(s[1], 0);
    }
    packet[6] = 0;
    assert!(ce_routes_index(true, &packet, &[2], &mut g, &mut rows, &mut s).unwrap());
    assert_eq!((s[0], rows[0].origin), (1, 2));
    packet[12] = 4;
    assert!(!index(&packet, 3, 2, 7));
}
