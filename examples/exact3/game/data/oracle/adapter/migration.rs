#[derive(Clone)]
pub struct Migration {
    step: k::GDMigration,
    shapes: Option<(Shape, Shape)>,
    apply: Option<Rc<Apply>>,
}
use gd_ffi as k;
impl Migration {
    pub fn source(&self) -> u64 {
        self.step.source
    }
    pub fn destination(&self) -> Option<u64> {
        self.step.keep.then_some(self.step.destination)
    }
    pub fn shapes(&self) -> Option<&(Shape, Shape)> {
        self.shapes.as_ref()
    }
    pub fn is_typed(&self) -> bool {
        self.step.typed
    }
    pub fn rewrite(&self, r: &mut Reader, w: &mut Writer) -> Result<bool, DecodeError> {
        if k::gd_apply(&self.step, 0, true, false).unwrap() == 1 {
            return self.apply.as_ref().unwrap()(r, w);
        }
        // Each header step is independent of the previous bytes. Keep
        // absolute progress in the reader and lend K bounded chunks.
        let mut buf = vec![0; r.rest().len().min(1 << 20)];
        loop {
            let n = buf.len().min(r.rest().len());
            let done = k::gd_header(&self.step, &r.rest()[..n], &mut buf).unwrap();
            crate::codec::status(done)?;
            r.take(done.pos as usize)?;
            w.raw(&buf[..done.written as usize]);
            if r.is_empty() {
                return Ok(done.tag == 5);
            }
            assert_ne!(done.pos, 0);
        }
    }
}
pub fn migrate<Old: Data + 'static, New: Data + 'static>(f: fn(Old) -> Option<New>) -> Migration {
    let pair = (Old::shape(), New::shape());
    let step = k::gd_migration(2, record_id(&pair.0), record_id(&pair.1)).unwrap();
    Migration {
        step,
        shapes: Some(pair),
        apply: Some(Rc::new(move |r, w| {
            let decoded = Old::decode(r);
            let phase = k::gd_apply(&step, 1, decoded.is_ok(), false).unwrap();
            if phase == 6 {
                return Err(decoded.err().unwrap());
            }
            assert_eq!(phase, 2);
            let value = f(decoded?);
            let mut action = k::gd_apply(&step, phase, true, value.is_some()).unwrap();
            if action == 3 {
                value.unwrap().encode(w);
                action = k::gd_apply(&step, action, true, true).unwrap();
            }
            Ok(action == 5)
        })),
    }
}
pub fn dropped(id: u64) -> Migration {
    Migration {
        step: k::gd_migration(0, id, 0).unwrap(),
        shapes: None,
        apply: None,
    }
}
pub fn renamed(old: u64, new: u64) -> Migration {
    Migration {
        step: k::gd_migration(1, old, new).unwrap(),
        shapes: None,
        apply: None,
    }
}
pub fn record_id(shape: &Shape) -> u64 {
    let (kind, id) = match shape {
        Shape::Record(r) => (15, r.id),
        Shape::Enum(e) => (16, e.id),
        _ => (0, 0),
    };
    k::gd_identity(kind, id).unwrap()
}

fn tags(fields: &[crate::Field]) -> Vec<u32> {
    fields.iter().map(|f| f.tag).collect()
}
fn flags(a: bool, b: bool, c: bool) -> u32 {
    u32::from(a) | u32::from(b) << 1 | u32::from(c) << 2
}

impl LoadReport {
    pub fn field_bytes(shape: &crate::Record, bytes: &[u8]) -> Result<Vec<Vec<u8>>, DecodeError> {
        let total = bytes.len();
        let (bytes, beyond) = crate::codec::window(bytes);
        let nodes = crate::shape::record_nodes(shape);
        let mut stack = vec![0; 3 * (nodes.len() / 8)];
        let mut ends = vec![0; shape.fields.len()];
        let answer = k::gd_field_bytes(&nodes, bytes, &mut ends, &mut stack).unwrap();
        crate::codec::past(&answer, beyond, total)?;
        crate::codec::status(answer)?;
        let mut at = 0;
        Ok(ends
            .into_iter()
            .map(|end| {
                let data = bytes[at..end as usize].to_vec();
                at = end as usize;
                data
            })
            .collect())
    }
    pub fn record(&mut self, id: u64, migrated: bool, changed: bool, removed: bool) -> usize {
        let n = self.records.len();
        let mut rows = vec![0; 6 * (n + 1)];
        for (r, b) in self.records.iter().zip(rows.chunks_exact_mut(6)) {
            b.copy_from_slice(&[r.id, 0, r.migrated, r.changed, r.defaulted, r.removed]);
            #[cfg(debug_assertions)]
            {
                b[1] = r.visited;
            }
        }
        let index = k::gd_change(
            &mut rows,
            crate::codec::index(n),
            id,
            flags(migrated, changed, removed),
        )
        .unwrap() as usize;
        if index == n {
            self.records.push(RecordChange::default());
        }
        let b = &rows[index * 6..];
        self.records[index] = RecordChange {
            id: b[0],
            #[cfg(debug_assertions)]
            visited: b[1],
            migrated: b[2],
            changed: b[3],
            defaulted: b[4],
            removed: b[5],
        };
        index
    }
    fn marshal(&self, extra: usize) -> Vec<u64> {
        let mut rows = vec![0; 5 * (self.fields.len() + extra)];
        for (f, b) in self.fields.iter().zip(rows.chunks_exact_mut(5)) {
            b.copy_from_slice(&[f.id, f.tag as u64, f.changed, f.defaulted, f.removed]);
        }
        rows
    }
    fn receive(&mut self, r: k::GDReport, rows: &[u64]) -> u64 {
        assert_eq!(r.code, 0);
        self.fields = rows
            .chunks_exact(5)
            .take(r.fields as usize)
            .map(|b| FieldChange {
                id: b[0],
                tag: b[1] as u32,
                changed: b[2],
                defaulted: b[3],
                removed: b[4],
            })
            .collect();
        if cfg!(debug_assertions) {
            r.work
        } else {
            0
        }
    }
    pub fn defaults(
        &mut self,
        id: u64,
        old: &crate::Record,
        supplied: &crate::Record,
        now: &crate::Record,
    ) -> bool {
        let mut found = [0];
        let mut rows = self.marshal(now.fields.len());
        let r = k::gd_added(
            &mut rows,
            crate::codec::index(self.fields.len()),
            id,
            &tags(&old.fields),
            &tags(&supplied.fields),
            &tags(&now.fields),
            &mut found,
        )
        .unwrap();
        self.receive(r, &rows);
        found[0] != 0
    }
    pub fn removed_fields(&mut self, id: u64, fields: &[crate::Field]) -> u64 {
        let mut rows = self.marshal(fields.len());
        let r = k::GDReport {
            fields: crate::codec::index(self.fields.len()),
            ..Default::default()
        };
        let mut nodes = vec![0; rows.len() / 5 * 6];
        let next = k::gd_removed_fields(&r, &mut rows, &mut nodes, id, &tags(fields)).unwrap();
        self.receive(next, &rows)
    }
    pub fn field(&mut self, id: u64, tag: u32, changed: bool, defaulted: bool, removed: bool) {
        self.field_counted(id, tag, changed, defaulted, removed);
    }
    pub fn field_counted(
        &mut self,
        id: u64,
        tag: u32,
        changed: bool,
        defaulted: bool,
        removed: bool,
    ) -> u64 {
        let mut rows = self.marshal(1);
        let r = k::gd_field_change(
            &mut rows,
            crate::codec::index(self.fields.len()),
            id,
            tag,
            flags(changed, defaulted, removed),
        )
        .unwrap();
        self.receive(r, &rows)
    }
}
