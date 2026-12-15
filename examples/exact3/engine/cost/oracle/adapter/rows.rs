use super::*;

pub(super) fn positioned_press_laws() -> Vec<(String, f64, f64)> {
    let plan = rows_plan();
    let mut best = [0; 6];
    let positions = ["first", "middle", "last"];
    for (p, position) in positions.iter().enumerate() {
        for (i, n) in [10, 10000].into_iter().enumerate() {
            let row = ffi::ec_position(p as u32, n).unwrap();
            let mut minima = [u64::MAX; 8];
            for _ in 0..7 {
                let mut e = core_engine(&plan);
                let mut s = Snapshot::default();
                listed(&mut e, &mut s, &bodies(n as usize, false));
                let node = find(&mut e, &format!("row-{row}"));
                let (_, input) = measured(|| event(&mut e, Event::Press { node }));
                let (r, take) = measured(|| e.take_revision().unwrap().unwrap());
                let (applied, apply) = measured(|| s.apply(&r));
                applied.unwrap();
                assert!(s
                    .tables()
                    .sides
                    .texts
                    .values()
                    .any(|(_, t)| t == &format!("Note {row} 1")));
                let h = r.header;
                let ack = Acknowledgement::new(h.session, h.revision, h.generation);
                let (_, ack) = measured(|| accepted(e.acknowledge(ack)));
                let costs: Vec<_> = [input, take, apply, ack]
                    .into_iter()
                    .flat_map(|c| [c.instructions, c.ns])
                    .collect();
                assert!(ffi::ec_minimum(&mut minima, &costs).unwrap());
            }
            best[3 * i + p] = minima[0];
            for (name, c) in [
                "raw press",
                "take revision",
                "snapshot apply",
                "acknowledgement",
            ]
            .into_iter()
            .zip(minima.chunks(2))
            {
                println!(
                    "ROW_PHASE {position} {n} {name}: {} instructions, {} ns",
                    c[0], c[1]
                );
            }
        }
    }
    positions
        .into_iter()
        .map(|p| format!("rows.core.1.press-{p}.10-10000"))
        .chain([10, 10000].map(|n| format!("rows.core.1.press-positions.{n}")))
        .enumerate()
        .map(|(i, key)| (key, ffi::ec_ratio(&best, i as u32).unwrap(), 1.25))
        .collect()
}
