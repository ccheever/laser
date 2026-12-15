// Input-only stand-ins for the plan accessors the pinned request uses.
use super::{carrier, quote, template, Carrier, Checked};
use plan_oracle::{TypeKind, TypesId};
#[derive(Clone, Copy)]
struct Id(u32);
mod exact_plan {
    pub use plan_oracle::Plan;
    #[derive(Clone, Copy)]
    pub struct FetchesRow {
        pub source: super::Id,
        pub method: usize,
        pub url: usize,
        pub origin: usize,
        pub params: usize,
        pub headers: usize,
        pub body: usize,
        pub document: usize,
        pub pointer: usize,
    }
}
struct Field {
    name: usize,
    ty: TypesId,
}
struct Shape {
    kind: TypeKind,
    elem: Option<TypesId>,
    fields: Vec<Id>,
}
struct Signature {
    params: Start,
}
struct Start {
    start: u32,
}
struct Plan<'a> {
    words: [&'a str; 5],
    parts: [Vec<(&'a str, &'a str)>; 2],
    fields: Vec<Field>,
    sources: [Signature; 1],
    source_params: Vec<Field>,
    types: Vec<Shape>,
}
impl Plan<'_> {
    fn str(&self, id: usize) -> &str {
        self.words[id]
    }
    fn fetch_parts(&self, id: usize) -> impl Iterator<Item = (&str, &str)> {
        self.parts[id].iter().copied()
    }
    fn type_(&self, id: TypesId) -> &Shape {
        &self.types[id.0 as usize]
    }
}

pub(super) fn trial(
    i: usize,
    s: &str,
    rand: &[u8],
    out: &mut [u8],
    parts: &mut [u8],
    tmp: &mut [u8],
) {
    let body = ["", "json", "graphql", "other", "json"][rand[0] as usize % 5];
    let origin = ["", "serving"][rand[1] as usize % 2];
    let url = ["/{x}", "/{y}", s][rand[2] as usize % 3];
    let header = ["ACCEPT", "X", "coNTent-TYPE", ""][rand[3] as usize % 4];
    let raw = if rand[4] % 2 == 0 { s } else { "{x}" };
    let n = rand[5] as usize % 3;
    let names = ["x", "a"];
    let mut rows = vec![];
    let mut types = vec![];
    let depth = if i % 128 < 3 {
        63 + i % 128
    } else {
        rand[6] as usize % 5
    };
    for index in 0..=depth {
        let kind = if index < depth {
            TypeKind::List
        } else {
            [
                TypeKind::Number,
                TypeKind::String,
                TypeKind::Bool,
                TypeKind::Unit,
                TypeKind::Option,
                TypeKind::List,
                TypeKind::Record,
            ][rand[7] as usize % 7]
        };
        let elem = if index < depth {
            Some(TypesId(u32::try_from(index).unwrap() + 1))
        } else {
            None
        };
        rows.extend([kind as u32, elem.map_or(u32::MAX, |v| v.0), 0, 0, 0]);
        types.push(Shape {
            kind,
            elem,
            fields: vec![],
        });
    }
    let plan = Plan {
        words: ["POST", url, origin, body, s],
        parts: [
            names[..n].iter().map(|name| (*name, "")).collect(),
            vec![(header, raw)],
        ],
        fields: vec![],
        sources: [Signature {
            params: Start { start: 0 },
        }],
        source_params: (0..n)
            .map(|_| Field {
                name: 0,
                ty: TypesId(0),
            })
            .collect(),
        types,
    };
    let row = exact_plan::FetchesRow {
        source: Id(0),
        method: 0,
        url: 1,
        origin: 2,
        params: 0,
        headers: 1,
        body: 3,
        document: 4,
        pointer: 0,
    };
    let want = request(&plan, &row);
    let h = [header, raw].concat();
    let got = super::k::web_sources_request(
        b"POST",
        url.as_bytes(),
        origin.as_bytes(),
        body.as_bytes(),
        s.as_bytes(),
        h.as_bytes(),
        &[
            0,
            u32::try_from(header.len()).unwrap(),
            u32::try_from(h.len()).unwrap(),
        ],
        u32::try_from(n).unwrap(),
        &rows,
        &[0, 0][..n],
        &[0, 1, 2][..=n],
        &b"xa"[..n],
        out,
        parts,
        tmp,
    )
    .unwrap();
    super::compare("request", s.as_bytes(), want, out, got)
}
