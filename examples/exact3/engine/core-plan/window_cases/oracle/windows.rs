// Mounted as a sibling method in a scratch copy. Keep the original body
// intact. Read the backing slices without incrementing logical work.
#[cfg(test)]
impl SizeIndex {
    pub fn window_led(
        &self,
        offset: f64,
        viewport: f64,
        lead: [f64; 2],
        pins: [Option<&str>; 2],
    ) -> Result<Window, IndexError> {
        use std::io::Write;
        let entries = work::entries();
        let visits = self.tree.visits.get();
        let answer = self.reference_window(offset, viewport, lead, pins);
        let mut log = std::io::stderr().lock();
        let thread = std::thread::current();
        let name = thread.name().unwrap();
        write!(
            log,
            "\nWINDOW {name} {} {} {} {} {} {} {} {} {} {}",
            self.tree.base,
            self.tree.head,
            self.len(),
            self.leading.to_bits(),
            self.trailing.to_bits(),
            self.gap.to_bits(),
            offset.to_bits(),
            viewport.to_bits(),
            lead[0].to_bits(),
            lead[1].to_bits()
        )
        .unwrap();
        for pin in pins {
            let at = pin
                .and_then(|k| self.positions.get(k))
                .map_or(u32::MAX, |p| u32::try_from(p.wrapping_sub(self.ends.origin)).unwrap());
            write!(log, " {at}").unwrap();
        }
        let start = self.tree.base + self.tree.head;
        let sums = &self.tree.sums.as_slice()[start..start + self.len()];
        let epochs = &self.tree.measured.as_slice()[start..start + self.len()];
        let row = |i: usize| (sums[i].to_bits(), epochs[i] == self.epoch);
        let mut i = 0;
        while i < sums.len() {
            let (bits, measured) = row(i);
            i += 1;
            while i < sums.len() && row(i) == (bits, measured) {
                i += 1;
            }
            write!(log, " {i} {bits} {}", u8::from(measured)).unwrap();
        }
        write!(
            log,
            " | {} {}",
            self.tree.visits.get() - visits,
            work::entries()
                - entries
                - if answer.is_ok() {
                    pins.into_iter().flatten().count() as u64
                } else {
                    0
                }
        )
        .unwrap();
        match &answer {
            Ok(w) => {
                write!(log, " 0 {}", w.offset.to_bits()).unwrap();
                for r in [&w.visible, &w.overscan].into_iter().chain(&w.segments) {
                    let start = u32::try_from(r.start).unwrap();
                    let end = u32::try_from(r.end).unwrap();
                    write!(log, " {}", (u64::from(start) << 32) | u64::from(end)).unwrap();
                }
            }
            Err(IndexError::InvalidGeometry) => write!(log, " 2").unwrap(),
            other => panic!("unexpected window reply {other:?}"),
        }
        writeln!(log).unwrap();
        answer
    }
}

#[test]
fn cp_window_cases_boundaries() {
    let mut index = SizeIndex::new(5.).unwrap();
    let mut seed = 0xdc46_d933_u32;
    for n in [0, 1, 7, 17] {
        let keys: Vec<Rc<str>> = (0..n).map(|i| Rc::from(i.to_string())).collect();
        index.replace_keys(keys, None).unwrap();
        for i in 0..n {
            let token = index.measurement_token_at(i).unwrap();
            index
                .set_measured_height_at(i, token, if i % 3 == 0 { 0. } else { 5. })
                .unwrap();
        }
        for (x, v) in [
            (0., 0.),
            (5., 5.),
            (-1., 1.),
            (1., -1.),
            (f64::NAN, 1.),
            (2., f64::INFINITY),
            (-0., -0.),
            (-f64::from_bits(1), f64::from_bits(1)),
            (f64::from_bits(1), -f64::from_bits(1)),
            (f64::MAX, 0.),
            (f64::INFINITY, 0.),
            (f64::NEG_INFINITY, -1.),
            (0., f64::MAX),
            (0., f64::NAN),
            (f64::NAN, f64::NAN),
        ] {
            let _ = index.window_led(x, v, [0., 0.], [None, None]);
        }
        let maximum = index.max_offset(5.).max(0.);
        for edge in [5., maximum] {
            for x in [edge.next_down(), edge, edge.next_up()] {
                let _ = index.window_led(x, 5., [0., 0.], [Some("0"), Some("0")]);
            }
        }
        for _ in 0..8 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let _ = index.window_led(
                (seed % 120) as f64,
                ((seed >> 8) % 35) as f64,
                [3., 6.],
                [Some("0"), Some("6")],
            );
        }
    }
}
