// Mixed edits cross page and word boundaries, including sparse holes.
// Use the stock fixture and report the same public state on each build.
#[test]
fn history_transitions() {
    let rounds: usize = std::env::var("GRAPH_CASES").unwrap().parse().unwrap();
    let mut seed = 0x67736565_u32;
    for width in [64, 512] {
        let mut s = store(width);
        let slot = s.slot::<Place>();
        let ids: Vec<_> = (0..width * 3 + 1).map(|_| s.spawn(())).collect();
        let mut reference = s.revision();
        let mut capture = s.capture();
        for step in 0..rounds {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let index = match step % 13 {
                0 => 0,
                1 => 63,
                2 => 64,
                3 => width - 1,
                4 => width,
                5 => width * 3,
                _ => (seed >> 6) as usize % ids.len(),
            };
            let e = ids[index];
            match seed & 15 {
                0 => { reference = s.revision(); s.close_marks(); },
                1 => { capture = s.capture(); },
                2 => { s.restore(&capture); },
                3 => { s = Store::open(&capture); reference = Revision(0); },
                4..=7 => { s.remove::<Place>(e); },
                8..=9 => { s.close_marks(); },
                _ => s.insert(e, Place(seed)),
            }
            let spans = s.changed_pages::<Place>(reference).collect::<Vec<_>>();
            let present = s.column_row_marked(slot,e.index,reference);
            let changed = s.changed::<Place>(reference).collect::<Vec<_>>();
            println!("CHECK {width} {step} {seed} {index} {} {present} {spans:?} {changed:?}",s.revision().0);
        }
    }
}
