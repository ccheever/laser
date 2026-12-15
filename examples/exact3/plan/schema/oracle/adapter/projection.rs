// View of K's immutable validated token index. Only the other generators
// need their original Rust structs. No Rust JSON reader or serde defaults.
#[derive(Clone, Copy)]
struct Token<'a> {
    text: &'a [u8],
    ends: &'a [u32],
    start: usize,
}

impl<'a> Token<'a> {
    fn end(self) -> usize {
        self.ends[self.start] as usize
    }
    fn bytes(self) -> &'a [u8] {
        &self.text[self.start..self.end()]
    }
    fn string(self) -> String {
        let mut bytes = vec![0; self.end() - self.start];
        let mut next = [0];
        let size = k::base_unquote(self.text, self.start as u32, &mut next, &mut bytes).unwrap();
        assert_eq!(next[0] as usize, self.end());
        bytes.truncate(size.try_into().unwrap());
        String::from_utf8(bytes).unwrap()
    }
    fn children(self) -> impl Iterator<Item = Self> {
        let mut start = self.start + 1;
        std::iter::from_fn(move || {
            if start >= self.end() - 1 {
                return None;
            }
            let child = Self { start, ..self };
            start = child.end() + 1;
            Some(child)
        })
    }
    fn pairs(self) -> impl Iterator<Item = (Self, Self)> {
        let mut children = self.children();
        std::iter::from_fn(move || Some((children.next()?, children.next().unwrap())))
    }
    fn field(self, key: &str) -> Option<Self> {
        self.pairs().find_map(|(k, v)| {
            let token = k.bytes();
            (token[1..token.len() - 1] == *key.as_bytes()).then_some(v)
        })
    }
    fn flag(self, key: &str) -> bool {
        self.field(key).is_some_and(|v| v.bytes() == b"true")
    }
    fn name(self) -> String {
        self.field("name").unwrap().string()
    }
    fn strings(self) -> Vec<String> {
        self.children().map(Self::string).collect()
    }
    fn fields(self) -> Vec<Field> {
        self.children()
            .map(|f| Field {
                name: f.name(),
                codec: f.field("codec").unwrap().string(),
            })
            .collect()
    }
    fn project(self) -> Schema {
        Schema {
            format_version: u32::from(self.field("formatVersion").unwrap().bytes()[0] - b'0'),
            header: self.field("header").map(Self::fields).unwrap_or_default(),
            tables: self
                .field("tables")
                .unwrap()
                .children()
                .map(|t| Table {
                    name: t.name(),
                    omit_empty_tail: t.flag("omit_empty_tail"),
                    format_extension: t.flag("format_extension"),
                    component_extension: t.flag("component_extension"),
                    component_frames_extension: t.flag("component_frames_extension"),
                    paginated_extension: t.flag("paginated_extension"),
                    fields: t.field("fields").unwrap().fields(),
                })
                .collect(),
            enums: self
                .field("enums")
                .unwrap()
                .pairs()
                .map(|(key, choices)| (key.string(), choices.strings()))
                .collect(),
            opcodes: self
                .field("opcodes")
                .unwrap()
                .children()
                .map(|op| Opcode {
                    name: op.name(),
                    operands: op.field("operands").unwrap().strings(),
                    format_extension: op
                        .field("format_extension")
                        .filter(|t| t.bytes() != b"null")
                        .map(Self::string),
                })
                .collect(),
            stdlib: self
                .field("stdlib")
                .unwrap()
                .children()
                .map(|f| StdlibEntry {
                    name: f.name(),
                    params: f.field("params").unwrap().strings(),
                    optional: f.field("optional").map(Self::strings).unwrap_or_default(),
                    locale: f.flag("locale"),
                    returns: f.field("returns").unwrap().string(),
                })
                .collect(),
        }
    }
}
