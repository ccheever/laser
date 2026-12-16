use contract_syntax::{Field, ShapeDecl, Span, TypeExpr};
struct Doc<'a> {
    rows: &'a [u64],
    bytes: &'a [u8],
    span: Span,
}

impl Doc<'_> {
    fn slot(&self, id: u64) -> &[u64] {
        assert!(id < self.rows[1]);
        let at = self.rows.len() - 5 * (id as usize + 1);
        &self.rows[at..at + 5]
    }
    fn data(&self, id: u64, kind: u64, tag: u64) -> &[u64] {
        let r = self.slot(id);
        assert_eq!((r[0], r[1]), (kind, tag));
        &self.rows[r[2] as usize..(r[2] + r[3]) as usize]
    }
    fn text(&self, id: u64) -> String {
        let r = self.slot(id);
        assert_eq!((r[0], r[1]), (0, 0));
        std::str::from_utf8(&self.bytes[r[2] as usize..(r[2] + r[3]) as usize])
            .unwrap()
            .into()
    }
    fn ty(&self, mut id: u64) -> TypeExpr {
        let mut stack = Vec::new();
        let mut leaf = loop {
            let tag = self.slot(id)[1];
            let &[first, span] = self.data(id, 38, tag) else {
                panic!("type arity")
            };
            assert_eq!(span, 0);
            match tag {
                0 => {
                    break TypeExpr::Enum(
                        self.data(first, 0, 2)
                            .iter()
                            .map(|&s| self.text(s))
                            .collect(),
                        self.span,
                    );
                }
                2 => break TypeExpr::Named(self.text(first), self.span),
                3 | 4 => {
                    stack.push(tag);
                    id = first;
                }
                _ => panic!("type tag"),
            }
        };
        while let Some(tag) = stack.pop() {
            leaf = match tag {
                3 => TypeExpr::Option(Box::new(leaf), self.span),
                4 => TypeExpr::List(Box::new(leaf), self.span),
                _ => unreachable!(),
            }
        }
        leaf
    }
    fn field(&self, id: u64) -> Field {
        let &[name, ty, 0] = self.data(id, 37, 0) else {
            panic!("field arity")
        };
        Field {
            name: self.text(name),
            ty: self.ty(ty),
            span: self.span,
        }
    }
    fn shape(&self, id: u64) -> ShapeDecl {
        let &[name, items, 0] = self.data(id, 33, 0) else {
            panic!("shape arity")
        };
        ShapeDecl {
            name: self.text(name),
            fields: self
                .data(items, 0, 2)
                .iter()
                .map(|&id| self.field(id))
                .collect(),
            span: self.span,
        }
    }
}

pub(crate) fn shapes(src: &[u8], span: Span) -> Result<Vec<ShapeDecl>, String> {
    let mut size = src.len().clamp(128, u32::MAX as usize);
    loop {
        let mut rows = vec![0; size];
        let mut bytes = vec![0; size];
        let status = cli_k::shapes::cli_declaration_shapes(src, 0, &mut rows, &mut bytes).unwrap();
        let doc = Doc {
            rows: &rows,
            bytes: &bytes,
            span,
        };
        if status != -1 {
            crate::pkg_trace::record("shapes", 1);
        }
        match status {
            -1 if size < u32::MAX as usize => size = size.saturating_mul(2).min(u32::MAX as usize),
            0 => {
                return Ok(doc
                    .data(rows[4], 0, 2)
                    .iter()
                    .map(|&id| doc.shape(id))
                    .collect());
            }
            1 => return Err(doc.text(rows[4])),
            _ => panic!("shape transport {status}"),
        }
    }
}
use serde_json::{Map, Value};

// The Value already belongs to the CLI. Lend its tags, raw scalar
// payloads and string bytes to K in the order supplied by its owner.
#[derive(Default)]
pub(crate) struct Tape {
    events: Vec<u64>,
    strings: Vec<u8>,
}
impl Tape {
    fn item(&mut self, tag: u64, payload: u64) {
        self.events.extend([tag, payload]);
    }
    fn text(&mut self, tag: u64, value: &str) {
        self.item(tag, value.len() as u64);
        self.strings.extend_from_slice(value.as_bytes());
    }
    fn map(&mut self, values: &Map<String, Value>) {
        self.item(3, 0);
        for (k, v) in values {
            self.text(5, k);
            self.put(v);
        }
        self.item(4, 0);
    }
    fn array(&mut self, values: &[Value]) {
        self.item(1, 0);
        for v in values {
            self.put(v);
        }
        self.item(2, 0);
    }
    fn put(&mut self, v: &Value) {
        match v {
            Value::Null => self.item(7, 0),
            Value::String(s) => self.text(6, s),
            Value::Array(a) => self.array(a),
            Value::Object(o) => self.map(o),
            Value::Bool(v) => self.item(if *v { 8 } else { 12 }, 0),
            Value::Number(n) => {
                if let Some(raw) = n.as_u64() {
                    self.item(9, raw);
                } else if let Some(raw) = n.as_i64() {
                    self.item(10, raw as u64);
                } else {
                    self.item(11, n.as_f64().unwrap().to_bits());
                }
            }
        }
    }
    fn string(s: &str) -> Self {
        let mut data = Self::default();
        data.text(6, s);
        data
    }
    fn one(v: &Value) -> Self {
        let mut data = Self::default();
        data.put(v);
        data
    }
    fn pair(a: &Value, b: &Value) -> Self {
        let mut data = Self::default();
        data.item(1, 0);
        data.put(a);
        data.put(b);
        data.item(2, 0);
        data
    }
    fn object(map: &Map<String, Value>) -> Self {
        let mut data = Self::default();
        data.map(map);
        data
    }
    fn optional(&mut self, s: Option<&str>) {
        if let Some(text) = s {
            self.text(6, text);
        } else {
            self.item(7, 0);
        }
    }
    fn project<T>(
        &self,
        op: u32,
        arg: &str,
        span: Span,
        read: impl FnOnce(&Doc, u64) -> T,
    ) -> Result<T, String> {
        let mut size = self
            .strings
            .len()
            .saturating_add(self.events.len().saturating_mul(6))
            .clamp(128, u32::MAX as usize);
        loop {
            let mut rows = vec![0; size];
            let mut bytes = vec![0; size];
            let status = cli_k::typed::cli_package_project(
                op,
                &self.events,
                &self.strings,
                arg.as_bytes(),
                &mut rows,
                &mut bytes,
            )
            .unwrap();
            let doc = Doc {
                rows: &rows,
                bytes: &bytes,
                span,
            };
            if status != -1 && (op != 16 || self.events.len() > 4) {
                crate::pkg_trace::record("typed", 1);
            }
            match status {
                -1 if size < u32::MAX as usize => {
                    size = size.saturating_mul(2).min(u32::MAX as usize)
                }
                0 => return Ok(read(&doc, rows[4])),
                1 => return Err(doc.text(rows[4])),
                2 => panic!("{}", doc.text(rows[4])),
                _ => panic!("declaration operation {op} returned {status}"),
            }
        }
    }
}

pub(crate) fn words(value: &Value) -> Result<String, String> {
    Tape::one(value).project(0, "", Span::default(), |doc, id| doc.text(id))
}
pub(crate) fn images(value: &Map<String, Value>) -> Result<(), String> {
    Tape::object(value).project(1, "", Span::default(), |_, _| ())
}
pub(crate) fn members(value: &Value, group: &str) -> Vec<String> {
    Tape::one(value)
        .project(4, group, Span::default(), |doc, id| {
            doc.data(id, 201, 1).iter().map(|&s| doc.text(s)).collect()
        })
        .unwrap()
}
pub(crate) fn groups<'a>(
    value: &Value,
    names: impl Iterator<Item = &'a str>,
) -> Result<(), String> {
    let mut data = Tape::default();
    data.item(1, 0);
    data.put(value);
    data.item(1, 0);
    for name in names {
        data.text(6, name);
    }
    data.item(2, 0);
    data.item(2, 0);
    data.project(5, "", Span::default(), |_, _| ())
}
pub(crate) fn extension(package: &str) -> String {
    Tape::string(package)
        .project(7, "", Span::default(), |doc, id| doc.text(id))
        .unwrap()
}
pub(crate) fn identity(json: &Value, selected: Option<&str>, pinned: bool) -> Result<(), String> {
    let mut data = Tape::default();
    data.item(1, 0);
    data.put(json);
    data.optional(selected);
    data.item(if pinned { 8 } else { 12 }, 0);
    data.item(2, 0);
    data.project(8, "", Span::default(), |_, _| ())
}
pub(crate) fn merge(tag: &str, old: Option<&str>, new: &str) -> Result<String, String> {
    let mut data = Tape::default();
    data.item(1, 0);
    data.text(6, tag);
    data.optional(old);
    data.text(6, new);
    data.item(2, 0);
    data.project(9, "", Span::default(), |doc, id| doc.text(id))
}
pub(crate) fn fields(map: &Map<String, Value>, span: Span) -> Result<Vec<Field>, String> {
    Tape::object(map).project(10, "", span, |doc, id| {
        doc.data(id, 0, 2).iter().map(|&f| doc.field(f)).collect()
    })
}
pub(crate) fn type_expr(ty: &str, span: Span) -> Result<TypeExpr, String> {
    Tape::string(ty).project(11, "", span, |doc, id| doc.ty(id))
}
pub(crate) fn shape_names(entry: &Value, interface: &Value) -> Vec<Value> {
    Tape::pair(&entry["options"], &interface["shapes"])
        .project(12, "", Span::default(), |doc, id| {
            doc.data(id, 0, 2)
                .iter()
                .map(|&k| Value::String(doc.text(k)))
                .collect()
        })
        .unwrap()
}
pub(crate) fn carries(ty: &Value, interface: &Value) -> bool {
    Tape::pair(ty, &interface["shapes"])
        .project(13, "", Span::default(), |doc, _| doc.rows[5] == 1)
        .unwrap()
}
pub(crate) fn bare(ty: &str) -> (&str, bool) {
    Tape::string(ty)
        .project(14, "", Span::default(), |doc, id| {
            let slot = doc.slot(id);
            (
                &ty[slot[2] as usize..(slot[2] + slot[3]) as usize],
                doc.rows[5] == 1,
            )
        })
        .unwrap()
}
pub(crate) fn acyclic(items: &[Value]) -> Result<(), String> {
    let mut data = Tape::default();
    data.array(items);
    data.project(15, "", Span::default(), |_, _| ())
}

pub(crate) fn ordered<'a>(tags: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut data = Tape::default();
    data.item(1, 0);
    for tag in tags {
        data.text(6, tag);
    }
    data.item(2, 0);
    data.project(16, "", Span::default(), |doc, id| {
        doc.data(id, 0, 2)
            .iter()
            .map(|&item| doc.text(item))
            .collect()
    })
    .unwrap()
}

impl Doc<'_> {
    fn json(&self, id: u64) -> Value {
        if id == u32::MAX as u64 {
            return Value::Null;
        }
        let tag = self.slot(id)[1];
        match tag {
            0 => Value::String(self.text(id)),
            1 => Value::Array(
                self.data(id, 201, 1)
                    .iter()
                    .map(|&v| self.json(v))
                    .collect(),
            ),
            3 => Value::Object(
                self.data(id, 201, 3)
                    .iter()
                    .map(|&pair| {
                        let &[key, value] = self.data(pair, 0, 3) else {
                            panic!("pair arity")
                        };
                        (self.text(key), self.json(value))
                    })
                    .collect(),
            ),
            7 => Value::Null,
            8 | 12 => Value::Bool(tag == 8),
            9 => Value::from(self.data(id, 201, 9)[0]),
            10 => Value::from(self.data(id, 201, 10)[0] as i64),
            11 => Value::from(f64::from_bits(self.data(id, 201, 11)[0])),
            _ => panic!("value tag"),
        }
    }
}

pub(crate) fn schema(
    json: &Value,
    digest: &str,
    mut publish: impl FnMut(&Value, &str, String, String) -> Result<(), String>,
) -> Result<(String, bool), String> {
    Tape::one(json).project(17, digest, Span::default(), |doc, id| {
        let package = doc.text(doc.rows[5]);
        for &row in doc.data(id, 201, 1) {
            let &[entry, extension, request] = doc.data(row, 201, 1) else {
                panic!("schema arity")
            };
            publish(
                &doc.json(entry),
                &package,
                doc.text(extension),
                doc.text(request),
            )?;
        }
        if doc.rows[7] != u32::MAX as u64 {
            return Err(doc.text(doc.rows[7]));
        }
        Ok((package, doc.rows[6] != 0))
    })?
}
pub(crate) fn request(slice: &str, digest: &str) -> String {
    Tape::string(slice)
        .project(18, digest, Span::default(), |doc, id| doc.text(id))
        .unwrap()
}
