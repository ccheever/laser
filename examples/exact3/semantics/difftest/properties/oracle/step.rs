    pub(crate) fn new(lines: &'a [String]) -> Self {
        let (text, ends) = crate::script::dt_lines(lines);
        let mut spans = vec![0; lines.len() * 4];
        let mut flags = 0;
        let n = crate::dt_ffi::dt_property_step(&text, &ends, &mut spans, &mut flags).unwrap();
        let ran = spans[..4*n as usize].chunks_exact(4).map(|w| {
            let line = &lines[w[0] as usize];
            let sub = |v:u64| &line[(v >> 32) as usize..v as u32 as usize];
            (sub(w[1]), sub(w[2]), sub(w[3]))
        }).collect();
        Self { lines, label: if flags & 256 == 0 { "" } else { &lines[0][3..] },
               ran, config: flags & 1 != 0, omitted: flags & 2 != 0, flags }
    }
    pub(crate) fn input(&self) -> bool { self.flags & 4 != 0 }
    pub(crate) fn clock(&self, previous: Option<&Self>) -> bool {
        crate::dt_ffi::dt_property_clock(previous.map_or(0, |p| p.flags), self.flags).unwrap()
    }
