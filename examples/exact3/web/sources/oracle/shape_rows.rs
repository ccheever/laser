// Type columns consumed by the original decode and list_maximum::limit.
use super::{quote, Checked};
use plan_oracle::{TypeKind, TypesId};
use std::cell::Cell;
pub(super) struct Facts {
    development: bool,
    pub(super) list_maximum: Cell<bool>,
}
struct Id(u32);
struct Fields {
    len: u32,
}
impl Fields {
    fn is_empty(&self) -> bool {
        self.len == 0
    }
    fn iter(&self) -> impl Iterator<Item = Id> {
        (0..self.len).map(Id)
    }
}
struct Field {
    name: usize,
    ty: TypesId,
}
struct Shape {
    kind: TypeKind,
    elem: Option<TypesId>,
    fields: Fields,
    maximum: u32,
}
struct Resource {
    ty: TypesId,
}
pub(super) struct Plan {
    resources: [Resource; 1],
    types: Vec<Shape>,
    fields: Vec<Field>,
    pub(super) facts: Facts,
    strict: bool,
    list_maxima: Vec<u32>,
}
impl Plan {
    fn str(&self, i: usize) -> &str {
        ["x", "a\n💡", "\\"][i]
    }
    fn type_(&self, id: TypesId) -> &Shape {
        &self.types[id.0 as usize]
    }
    fn field(&self, id: Id) -> &Field {
        &self.fields[id.0 as usize]
    }
    pub(super) fn list_maximum(&self, id: TypesId) -> Option<u32> {
        let m = self.type_(id).maximum;
        (m > 0).then_some(m)
    }
}
fn transactional(_: &Plan) -> bool {
    false
}
fn extended(p: &Plan) -> bool {
    p.strict
}

pub(super) fn trial(i: usize, bytes: &[u8], s: &str, out: &mut [u8], tmp: &mut [u8]) {
    use TypeKind::*;
    let page = bytes[1] & 1 != 0;
    let strict = page || bytes[1] & 2 != 0;
    let structured = bytes[1] & 4 != 0;
    let path = match bytes[3] % 4 {
        0 => None,
        1 => Some("@local/effects"),
        _ => Some(s),
    };
    let depth = if i % 1024 < 3 {
        63 + i % 1024
    } else {
        bytes[2] as usize % 6
    };
    let mut rows = vec![];
    let mut types = vec![];
    let mut maxima = vec![];
    let mut count = 0;
    for j in 0..=depth {
        let kind = if j == depth {
            [Number, Bool, String, Unit, Option, List, Record][bytes[4] as usize % 7]
        } else if depth > 5 || bytes[5 + j] & 1 == 0 {
            List
        } else {
            Option
        };
        let elem = (j < depth).then_some(TypesId(u32::try_from(j).unwrap() + 1));
        let maximum = if kind == List && bytes[6 + j % 8] % 2 == 1 && depth < 10 {
            1 + bytes[12] as u32
        } else {
            0
        };
        if maximum != 0 {
            maxima.push(maximum);
        }
        if matches!(kind, String | Record) {
            count = (bytes[14] % 4) as u32;
        }
        rows.extend([
            kind as u32,
            elem.map_or(u32::MAX, |v| v.0),
            0,
            count,
            maximum,
        ]);
        types.push(Shape {
            kind,
            elem,
            fields: Fields { len: count },
            maximum,
        });
    }
    let mut fields = vec![];
    let mut ids = vec![];
    for j in 0..count as usize {
        let kind = [Number, String, Bool, Unit][bytes[15 + j] as usize % 4];
        let id = u32::try_from(types.len()).unwrap();
        fields.push(Field {
            name: j,
            ty: TypesId(id),
        });
        ids.push(id);
        rows.extend([kind as u32, u32::MAX, 0, 0, 0]);
        types.push(Shape {
            kind,
            elem: None,
            fields: Fields { len: 0 },
            maximum: 0,
        });
    }
    let plan = Plan {
        resources: [Resource { ty: TypesId(0) }],
        types,
        fields,
        facts: Facts {
            development: structured,
            list_maximum: Cell::new(false),
        },
        strict,
        list_maxima: maxima,
    };
    assert_eq!(
        super::k::web_sources_has_record(0, &rows).unwrap(),
        i32::from(has_record(&plan)),
        "record case {i}: {rows:?}"
    );
    let offsets = &[0u32, 1, 7, 8][..=count as usize];
    let names = &"xa\n💡\\".as_bytes()[..offsets[count as usize] as usize];
    let want = if page {
        decode_reply(&plan, TypesId(0), "item", path, true)
    } else {
        decode(&plan, TypesId(0), "item", path)
    };
    let mut marks = [0];
    let n = super::k::web_sources_decode(
        0,
        &rows,
        &ids,
        offsets,
        names,
        b"item",
        path.unwrap_or_default().as_bytes(),
        path.is_some() as u8,
        strict as u8,
        structured as u8,
        page as u8,
        out,
        tmp,
        &mut marks,
    )
    .unwrap();
    if n < 0 && want.is_ok()
        || n >= 0 && want.as_deref().ok().map(str::as_bytes) != Some(&out[..n as usize])
    {
        eprintln!("case {i} rows={rows:?} input={bytes:?}");
    }
    super::compare("decode", s.as_bytes(), want, out, n);
    assert_eq!(
        plan.facts.list_maximum.get(),
        marks[0] != 0,
        "mark {i} rows={rows:?} bytes={bytes:?}"
    );
}
