use super::*;

fn row_name(row: u32, text: bool) -> String {
    let mut d = [0; 32];
    let len = ffi::ec_row_name(row, text, &mut d).unwrap();
    String::from_utf8(d[..len as usize].to_vec()).unwrap()
}

pub(super) fn positioned_press_laws() -> Vec<(String, f64, f64)> {
    let plan = rows_plan();
    let mut best = [0; 6];
    let mut minima = Vec::new();
    let mut trial = [0; 5];
    let mut index = 0;
    while ffi::ec_trial(index, &mut trial).unwrap() {
        let [p, n, row, cell, repeat] = trial;
        let mut e = core_engine(&plan);
        let mut s = Snapshot::default();
        listed(&mut e, &mut s, &bodies(n as usize, false));
        let node = find(&mut e, &row_name(row, false));
        let (_, input) = measured(|| event(&mut e, Event::Press { node }));
        let (r, take) = measured(|| e.take_revision().unwrap().unwrap());
        let (applied, apply) = measured(|| s.apply(&r));
        applied.unwrap();
        let witness = row_name(row, true);
        assert!(s.tables().sides.texts.values().any(|(_, t)| t == &witness));
        let h = r.header;
        let ack = Acknowledgement::new(h.session, h.revision, h.generation);
        let (_, ack) = measured(|| accepted(e.acknowledge(ack)));
        let costs: Vec<_> = [input, take, apply, ack]
            .into_iter()
            .flat_map(|c| [c.instructions, c.ns])
            .collect();
        if repeat == 0 {
            minima = [u64::MAX, 0].repeat(4)
        }
        assert!(ffi::ec_minimum(&mut minima, &costs).unwrap());
        index += 1;
        if repeat == 6 {
            best[cell as usize] = minima[0];
            let position = ["first", "middle", "last"][p as usize];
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
    let mut facts = Vec::new();
    let mut d = [0; 64];
    for i in 0.. {
        let len = ffi::ec_press_key(i, &mut d).unwrap();
        if len == u32::MAX {
            break;
        }
        facts.push((
            String::from_utf8(d[..len as usize].to_vec()).unwrap(),
            ffi::ec_ratio(&best, i).unwrap(),
            1.25,
        ));
    }
    facts
}
