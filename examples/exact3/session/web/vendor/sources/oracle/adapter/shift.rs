impl Shift {
    pub fn range(before: &str, span: Span) -> [u32; 2] {
        let mut offsets = [0; 2];
        assert!(k::ses_shift_range(
            before.as_bytes(),
            span.line,
            span.col,
            span.end_col,
            &mut offsets
        )
        .unwrap());
        offsets
    }
    pub fn new(file: &str, before: &str, after: &str, [start, end]: [u32; 2]) -> Self {
        let mut revisions = [0; 32];
        let mut delta = [0];
        assert!(k::ses_shift_new(
            before.as_bytes(),
            after.as_bytes(),
            &mut revisions,
            &mut delta
        )
        .unwrap());
        Self {
            file: file.into(),
            start,
            end,
            delta: delta[0],
            before: String::from_utf8(revisions[..16].to_owned()).unwrap(),
            after: String::from_utf8(revisions[16..].to_owned()).unwrap(),
            graph: None,
            held: None,
        }
    }
    pub(crate) fn advance_graph<'a>(&'a self, revision: &'a str) -> &'a str {
        let (before, after) = self
            .graph
            .as_ref()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .unwrap_or_default();
        if k::ses_shift_advance(self.graph.is_some(), before.as_bytes(), revision.as_bytes())
            .unwrap()
        {
            after
        } else {
            revision
        }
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
        let stale = k::ses_shift_apply(
            self.file.as_bytes(),
            self.before.as_bytes(),
            self.after.as_bytes(),
            self.start,
            self.end,
            self.delta,
            reverse,
            &data,
            &mut rows,
        )
        .unwrap();
        assert!(stale >= 0);
        let target = if reverse { &self.before } else { &self.after };
        for (i, (place, revision, slice)) in slots.into_iter().enumerate() {
            if i + 1 == stale as usize {
                return Err(StaleSelection::at(place, revision, target));
            }
            let row = &rows[i * 7..];
            if row[6] != 0 {
                place.start = row[4];
                place.end = row[5];
                revision.clone_from(target);
                if let Some(s) = slice {
                    *s = None;
                }
            }
        }
        Ok(())
    }
}
