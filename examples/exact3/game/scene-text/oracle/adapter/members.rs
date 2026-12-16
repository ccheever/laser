    let rows = RecordInput::new(desc, node, written, text);
    for (i, m) in rows.members.iter().enumerate() {
        let raw = rows.raw(i);
        let default = default_text(desc, m);
        visit(m, raw.or(default.as_deref()), raw);
    }
}

// Only byte ranges cross the lifetime of the borrowed or reparsed Value.
struct RecordInput<'a> {
    members: &'a [Member],
    text: std::borrow::Cow<'a,str>,
    tag: u32,
    pool: Vec<u8>,
    ends: Vec<u32>,
    spans: Vec<(usize,usize)>,
    controls: Vec<String>,
}
impl<'a> RecordInput<'a> {
    fn new(desc: &'a Desc, node: u32, written: Option<&Value>, text: impl Into<std::borrow::Cow<'a,str>>) -> Self {
        let members = match desc.node(node) {
            Node::Record(_,_,_,items) => items.as_slice(),
            _ => &[],
        };
        let (mut pool, mut ends) = (vec![], vec![]);
        let (tag,spans) = match written.map(|v| &v.v) {
            Some(V::Tuple(items)) => (16,items.iter().map(|v| v.span).collect()),
            Some(V::Record(fields)) => (18,fields.iter().map(|(key,v)| {
                pool.extend_from_slice(key.text.as_bytes());
                ends.push(pool.len().try_into().unwrap());
                v.span
            }).collect()),
            _ => (0,vec![]),
        };
        Self { members, text:text.into(), tag, pool, ends, spans, controls:vec![] }
    }

    fn raw(&self, i: usize) -> Option<&str> {
        let index = st_k::st_member(self.tag, i.try_into().unwrap(),
            self.spans.len().try_into().unwrap(), &self.pool, &self.ends,
            self.members[i].name.as_bytes()).unwrap();
        self.spans.get(index as usize).map(|&(a,b)| &self.text[a..b])
    }
}
