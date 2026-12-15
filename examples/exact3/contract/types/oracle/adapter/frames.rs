use crate::{frame, Ref, Scope, Shapes, Ty};
use ct_ffi::{frame::ffi as rows, frames::ffi as k};

fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}

fn unpack(scope: &mut Scope, w: &[u32], texts: &[&str], value: Ty) {
    let mut names = Vec::new();
    for b in w[5..5 + 4 * w[1] as usize].chunks_exact(4) {
        let r = match b[1] {
            7 => Ref::Item(b[2]),
            8 => Ref::Index(b[2]),
            9 => Ref::Bound(b[2]),
            10 => Ref::Local(b[2]),
            _ => unreachable!(),
        };
        let ty = match b[3] {
            0 => Ty::Unknown,
            1 => Ty::Number,
            2 => value.clone(),
            3 => match &value {
                Ty::List(t) | Ty::BoundedList(t, _) | Ty::Option(t) => t.as_ref().clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        names.push((texts[b[0] as usize].to_owned(), r, ty));
    }
    scope
        .frames
        .push(std::sync::Arc::new(frame::Frame::new(names, w[2] != 0)));
}

impl Scope {
    /// Install the K-produced item and optional position bindings.
    pub fn push_each_of(&mut self, item: &str, index: Option<&str>, list: Ty) {
        let mut w = [0; 17];
        let idx = index.map_or(u32::MAX, |_| 1);
        assert_eq!(
            k::ct_scope_push_each_of(&mut w, 0, idx, tag(&list), 3, 0, 1),
            Ok(0)
        );
        unpack(self, &w, &[item, index.unwrap_or("")], list);
    }
    /// Install a pattern frame.
    pub fn push_some_of(&mut self, name: &str, subject: Ty) {
        let mut w = [0; 17];
        assert_eq!(
            k::ct_scope_push_some_of(&mut w, 0, tag(&subject), 3, 0),
            Ok(0)
        );
        unpack(self, &w, &[name], subject);
    }
    /// Install an empty frame.
    pub fn push_none(&mut self) {
        let mut w = [0; 17];
        assert_eq!(k::ct_scope_push_none(&mut w), Ok(0));
        unpack(self, &w, &[], Ty::Unknown);
    }
    /// Install a local binding.
    pub fn push_let(&mut self, name: &str, index: u32, ty: Ty) {
        let mut w = [0; 17];
        assert_eq!(k::ct_scope_push_let(&mut w, 0, index, 2), Ok(0));
        unpack(self, &w, &[name], ty);
    }
}

fn append(dst: &mut Vec<u32>, text: &[u8], entries: &[u32]) {
    let start = dst.len();
    dst.resize(start + frame::words(entries.len() / 4), 0);
    let w = &mut dst[start..];
    assert_eq!(rows::ct_frame_new(w, 0, text, entries), Ok(0));
    assert_eq!(rows::ct_frame_prepare(w, text), Ok(0));
}

impl Shapes {
    /// Borrow the field selected by K from the original shape map.
    pub fn member(&self, obj: &Ty, name: &str) -> Option<(usize, &Ty)> {
        let mut text = Vec::new();
        let mut entries = Vec::new();
        let mut fields = Vec::new();
        let mut types = Vec::new();
        for (shape, decl) in &self.map {
            entries.extend([
                frame::key(&mut text, shape),
                0,
                0,
                u32::try_from(fields.len()).unwrap(),
            ]);
            let mut row = Vec::new();
            for (field, t) in decl {
                row.extend([
                    frame::key(&mut text, field),
                    0,
                    0,
                    u32::try_from(types.len()).unwrap(),
                ]);
                types.push(t);
            }
            append(&mut fields, &text, &row);
        }
        let mut catalog = Vec::new();
        append(&mut catalog, &text, &entries);
        let shape = match obj {
            Ty::Record(s) => s.as_bytes(),
            _ => &[],
        };
        let result = k::ct_shapes_member(
            tag(obj),
            0,
            0,
            &text,
            shape,
            name.as_bytes(),
            &catalog,
            &fields,
        )
        .unwrap();
        if result == u64::MAX {
            return None;
        }
        Some(((result >> 32) as usize, types[result as u32 as usize]))
    }
}
