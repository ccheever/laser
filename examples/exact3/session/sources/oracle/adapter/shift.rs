pub struct Shift {
    capture: k::SesShiftCapture,
    bytes: Vec<u8>,
    labels: Vec<u8>,
    prior: k::SesSourcePath,
    held: Option<(Identity, Option<String>)>,
}

impl Shift {
    pub fn range(before: &str, span: Span) -> [u32; 2] {
        let mut offsets = [0; 3];
        assert!(k::ses_shift_range(
            before.as_bytes(),
            span.line,
            span.col,
            span.end_col,
            &mut offsets
        )
        .unwrap());
        // K returns wrapped offsets and the first arithmetic fault.
        // Leave the panic policy to this crate's -C overflow-checks.
        match offsets[2] {
            0 => (),
            1 => {
                let _ = 0u32 - offsets[2];
            }
            2 => {
                let _ = u32::MAX + offsets[2];
            }
            _ => unreachable!(),
        }
        [offsets[0], offsets[1]]
    }
    pub fn new(file: &str, before: &str, after: &str, [start, end]: [u32; 2]) -> Self {
        let mut bytes = vec![0; file.len() + 32];
        let mut capture = Default::default();
        assert!(k::ses_sources_capture(
            &mut capture,
            &mut bytes,
            file.as_bytes(),
            before.as_bytes(),
            after.as_bytes(),
            start,
            end
        )
        .unwrap());
        Self {
            capture,
            bytes,
            labels: vec![],
            prior: Default::default(),
            held: None,
        }
    }

    pub(crate) fn with_graph(mut self, graph: Option<(String, String)>) -> Self {
        let present = graph.is_some();
        let (old, next) = graph.unwrap_or_default();
        self.labels.resize(old.len() + next.len(), 0);
        let held = self.capture.row.held;
        let size = k::ses_sources_attach(
            &mut self.capture,
            &mut self.labels,
            &mut self.prior,
            present,
            old.as_bytes(),
            next.as_bytes(),
            held,
        )
        .unwrap();
        self.labels.truncate(size.try_into().unwrap());
        self
    }
    pub(crate) fn with_held(mut self, held: Option<(Identity, Option<String>)>) -> Self {
        assert!(k::ses_sources_hold(&mut self.capture, u32::from(held.is_some())).unwrap());
        self.held = held;
        self
    }
    pub(crate) fn held(&self) -> Option<&(Identity, Option<String>)> {
        (self.capture.row.held != 0).then(|| self.held.as_ref().unwrap())
    }
    pub(crate) fn advance_graph<'a>(&'a self, revision: &'a str) -> &'a str {
        let (a, b) = self.labels.split_at(self.prior.size as usize);
        match k::ses_sources_advance(&self.capture, &self.labels, self.prior, revision.as_bytes())
            .unwrap()
        {
            0 => revision,
            1 => std::str::from_utf8(a).unwrap(),
            2 => std::str::from_utf8(b).unwrap(),
            _ => unreachable!(),
        }
    }
    pub fn apply(&self, identity: &mut Identity) -> Result<(), StaleSelection> {
        self.shift(identity, false)
    }
    pub fn revert(&self, identity: &mut Identity) -> Result<(), StaleSelection> {
        self.shift(identity, true)
    }
    fn shift(&self, id: &mut Identity, reverse: bool) -> Result<(), StaleSelection> {
        let mut slots = vec![(&mut id.place, &mut id.revision, None)];
        for c in id.call.iter_mut().chain(id.enclosing.iter_mut().flatten()) {
            slots.push((&mut c.place, &mut c.revision, Some(&mut c.slice)));
        }
        let mut data = vec![];
        let mut rows = vec![];
        for (p, r, _) in &slots {
            for s in [&p.file, r] {
                rows.extend([
                    u32::try_from(data.len()).unwrap(),
                    u32::try_from(s.len()).unwrap(),
                ]);
                data.extend_from_slice(s.as_bytes());
            }
            rows.extend([p.start, p.end, 0]);
        }
        let stale =
            k::ses_sources_move(&self.capture, &self.bytes, reverse, &data, &mut rows).unwrap();
        assert!(stale >= 0);
        let row = self.capture.row;
        let off = (if reverse { row.before } else { row.after }) as usize;
        let target = std::str::from_utf8(&self.bytes[off..off + 16]).unwrap();
        for (i, (place, revision, slice)) in slots.into_iter().enumerate() {
            if i + 1 == stale as usize {
                return Err(StaleSelection::at(place, revision, target));
            }
            let row = &rows[i * 7..];
            if row[6] != 0 {
                place.start = row[4];
                place.end = row[5];
                target.clone_into(revision);
                if let Some(s) = slice {
                    *s = None;
                }
            }
        }
        Ok(())
    }
}
