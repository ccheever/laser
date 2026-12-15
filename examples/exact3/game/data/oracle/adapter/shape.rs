// Convert between Rust's recursive declaration and the public K node layout.
// Synthetic variant entries have no separate Rust Shape.
#[derive(Default)]
struct Nodes<'a> {
    words: Vec<u64>,
    refs: Vec<Option<&'a Shape>>,
    retired: Vec<u64>,
}
impl<'a> Nodes<'a> {
    fn new(s: &'a Shape) -> Self {
        let mut nodes = Self::default();
        nodes.push(s, u32::MAX, 0);
        nodes
    }
    fn push(&mut self, s: &'a Shape, parent: u32, tag: u32) {
        let p = self.words.len();
        let (kind, id, n, cap) = match s {
            Shape::Seq(_, c) => (12, 0, 0, c.0),
            Shape::Str(c) => (11, 0, 0, c.0),
            Shape::Array(_, n) => (13, 0, *n, u32::MAX),
            Shape::Option(_) => (14, 0, 0, u32::MAX),
            Shape::Record(r) => (15, r.id, crate::codec::index(r.fields.len()), u32::MAX),
            Shape::Enum(e) => (16, e.id, crate::codec::index(e.variants.len()), u32::MAX),
            _ => (
                LEAVES.iter().position(|l| l == s).unwrap() as u64,
                0,
                0,
                u32::MAX,
            ),
        };
        self.refs.push(Some(s));
        self.words.extend([
            kind,
            id,
            n as u64,
            tag as u64,
            0,
            0,
            parent as u64,
            cap as u64,
        ]);
        match s {
            Shape::Array(a, _) | Shape::Seq(a, _) | Shape::Option(a) => {
                self.push(a, crate::codec::index(p), 0)
            }
            Shape::Record(r) => {
                for t in &r.retired.0 {
                    self.retired.extend([p as u64, *t as u64]);
                }
                for f in &r.fields {
                    self.push(&f.shape, crate::codec::index(p), f.tag);
                }
            }
            Shape::Enum(e) => {
                for v in &e.variants {
                    let a = self.words.len();
                    self.words.extend([
                        17,
                        e.id,
                        v.fields.len() as u64,
                        v.tag as u64,
                        0,
                        0,
                        p as u64,
                        v.planned.0 as u64,
                    ]);
                    self.refs.push(None);
                    for t in &v.retired.0 {
                        self.retired.extend([a as u64, *t as u64]);
                    }
                    for f in &v.fields {
                        self.push(&f.shape, crate::codec::index(a), f.tag);
                    }
                    self.words[a + 4] = self.words.len() as u64;
                }
            }
            _ => {}
        }
        self.words[p + 4] = self.words.len() as u64;
    }
    fn children(words: &[u64], p: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(p + 8), move |&i| {
            (i < words[p + 4] as usize).then(|| words[i + 4] as usize)
        })
        .take(words[p + 2] as usize)
    }
    fn fields(words: &[u64], p: usize) -> Vec<Field> {
        Self::children(words, p)
            .map(|q| Field {
                tag: words[q + 3] as u32,
                name: "",
                shape: Self::get(words, q),
                default: None,
            })
            .collect()
    }
    fn get(words: &[u64], p: usize) -> Shape {
        match words[p] {
            12 => Shape::Seq(Box::new(Self::get(words, p + 8)), Cap::NONE),
            13 => Shape::Array(
                Box::new(Self::get(words, p + 8)),
                u32::try_from(words[p + 2]).unwrap(),
            ),
            14 => Shape::Option(Box::new(Self::get(words, p + 8))),
            15 => Shape::Record(Record {
                id: words[p + 1],
                name: "",
                retired: Retired::default(),
                fields: Self::fields(words, p),
            }),
            16 => Shape::Enum(Enum {
                id: words[p + 1],
                name: "",
                variants: Self::children(words, p)
                    .map(|q| Variant {
                        tag: words[q + 3] as u32,
                        name: "",
                        fields: Self::fields(words, q),
                        planned: Planned::default(),
                        retired: Retired::default(),
                    })
                    .collect(),
            }),
            kind => LEAVES[kind as usize].clone(),
        }
    }
}
fn complete(r: &mut Reader, result: gd_ffi::GDReader) -> Done {
    let start = r.position();
    r.take(result.pos as usize)?;
    #[cfg(debug_assertions)]
    {
        r.steps += result.steps;
    }
    crate::codec::status_at(result, start)
}

pub(crate) fn record_nodes(record: &Record) -> Vec<u64> {
    let mut words = Nodes::new(&Shape::Record(record.clone())).words;
    gd_ffi::gd_measure(&mut words).unwrap();
    words
}

// The declaration's names in node preorder, one length-prefixed entry
// per node, as K's path_names reads them. Variants carry their own name.
fn shape_names(s: &Shape, out: &mut Vec<u8>, name: &str) {
    out.extend(crate::codec::index(name.len()).to_le_bytes());
    out.extend(name.as_bytes());
    match s {
        Shape::Seq(x, _) | Shape::Array(x, _) | Shape::Option(x) => shape_names(x, out, ""),
        Shape::Record(r) => {
            for f in &r.fields {
                shape_names(&f.shape, out, f.name)
            }
        }
        Shape::Enum(e) => {
            for v in &e.variants {
                out.extend(crate::codec::index(v.name.len()).to_le_bytes());
                out.extend(v.name.as_bytes());
                for f in &v.fields {
                    shape_names(&f.shape, out, f.name)
                }
            }
        }
        _ => {}
    }
}
