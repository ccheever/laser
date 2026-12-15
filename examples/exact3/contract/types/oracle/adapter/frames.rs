use crate::{frame, Ref, Scope, Shapes, Ty};
use ct_ffi::frames::ffi as k;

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

impl Shapes {
    /// Resolve a member through the same K field index as record construction.
    pub fn member(&self, obj: &Ty, name: &str) -> Option<(usize, &Ty)> {
        if !k::ct_shapes_member_ready(tag(obj)).unwrap() {
            return None;
        }
        let Ty::Record(shape) = obj else {
            unreachable!()
        };
        self.field(shape, name)
    }
}
