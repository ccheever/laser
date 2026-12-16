use super::*;

fn row_name(row: u32, text: bool) -> String {
    let mut d = [0; 32];
    let len = ffi::ec_row_name(row, text, &mut d).unwrap();
    String::from_utf8(d[..len as usize].to_vec()).unwrap()
}

pub(super) fn positioned_press_laws() -> Vec<(String, f64, f64)> {
    let plan = rows_plan();
    let mut readings = Vec::new();
    let mut trial = [0; 5];
    let mut steps = [0; 8];
    let count = ffi::ec_press_ops(&mut steps).unwrap();
    for index in 0.. {
        if !ffi::ec_trial(index, &mut trial).unwrap() {
            break;
        }
        let [_, n, row, _, _] = trial;
        let mut e = core_engine(&plan);
        let mut s = Snapshot::default();
        let mut node = 0;
        let mut rev: Option<Revision> = None;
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
                    let tables = s.tables();
                    let texts =
                        drive::text_column(tables.sides.texts.values().map(|(_, t)| t.as_str()));
                    assert_eq!(ffi::ec_witness(0, n, row, 0, &texts).unwrap(), 0);
                    continue;
                }
                b'C' => {
                    let h = rev.as_ref().unwrap().header;
                    let ack = Acknowledgement::new(h.session, h.revision, h.generation);
                    measured(|| accepted(e.acknowledge(ack))).1
                }
                _ => unreachable!(),
            };
            readings.push(c);
        }
    }
    let mut facts = [ffi::EcFact::default(); 5];
    let mut names = [0; 192];
    let mut log = [0; 3072];
    let n = ffi::ec_press_report(&readings, &mut log, &mut names, &mut facts).unwrap();
    print!("{}", std::str::from_utf8(&log[..n as usize]).unwrap());
    facts
        .into_iter()
        .map(|f| {
            let i = f.offset as usize;
            let key = std::str::from_utf8(&names[i..i + f.length as usize]).unwrap();
            (key.to_owned(), f.ratio, f.bound)
        })
        .collect()
}
