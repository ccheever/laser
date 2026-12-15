use super::*;

fn row_name(row: u32, text: bool) -> String {
    let mut d = [0; 32];
    let len = ffi::ec_row_name(row, text, &mut d).unwrap();
    String::from_utf8(d[..len as usize].to_vec()).unwrap()
}

fn label(i: u32) -> String {
    let mut d = [0; 32];
    let n = ffi::ec_press_label(i, &mut d).unwrap();
    String::from_utf8(d[..n as usize].to_vec()).unwrap()
}
pub(super) fn positioned_press_laws() -> Vec<(String, f64, f64)> {
    let plan = rows_plan();
    let mut best = [0; 6];
    let mut minima = [0; 8];
    let mut trial = [0; 5];
    let mut steps = [0; 8];
    let count = ffi::ec_press_ops(&mut steps).unwrap();
    for index in 0.. {
        if !ffi::ec_trial(index, &mut trial).unwrap() {
            break;
        }
        let [p, n, row, _, _] = trial;
        let mut e = core_engine(&plan);
        let mut s = Snapshot::default();
        let mut node = 0;
        let mut rev: Option<Revision> = None;
        let mut costs = Vec::with_capacity(8);
        for &step in &steps[..count as usize] {
            let c = match step {
                b'l' => {
                    listed(&mut e, &mut s, &bodies(n as usize, false));
                    continue;
                }
                b'f' => {
                    node = find(&mut e, &row_name(row, false));
                    continue;
                }
                b'P' => measured(|| event(&mut e, Event::Press { node })).1,
                b'T' => {
                    let (r, c) = measured(|| e.take_revision().unwrap().unwrap());
                    rev = Some(r);
                    c
                }
                b'A' => {
                    let r = rev.as_ref().unwrap();
                    let (a, c) = measured(|| s.apply(r));
                    a.unwrap();
                    c
                }
                b'w' => {
                    let witness = row_name(row, true);
                    assert!(s.tables().sides.texts.values().any(|(_, t)| {
                        ffi::ec_same(true, t.as_bytes(), witness.as_bytes()).unwrap() == 0
                    }));
                    continue;
                }
                b'C' => {
                    let h = rev.as_ref().unwrap().header;
                    let ack = Acknowledgement::new(h.session, h.revision, h.generation);
                    measured(|| accepted(e.acknowledge(ack))).1
                }
                _ => unreachable!(),
            };
            costs.extend([c.instructions, c.ns]);
        }
        match ffi::ec_cell(index, &costs, &mut minima, &mut best).unwrap() {
            0 => continue,
            1 => {
                for (i, c) in minima.chunks(2).enumerate() {
                    println!(
                        "ROW_PHASE {} {n} {}: {} instructions, {} ns",
                        label(p),
                        label(3 + i as u32),
                        c[0],
                        c[1]
                    );
                }
            }
            _ => unreachable!(),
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
            ffi::ec_press_bound().unwrap(),
        ));
    }
    facts
}
