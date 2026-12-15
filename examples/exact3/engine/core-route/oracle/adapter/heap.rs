use super::*;
#[derive(Clone)]
pub struct Heap(pub Vec<u32>);
impl Heap {
    pub fn work(&self, mut f: impl FnMut(&mut [u32]) -> u32) -> (Heap, u32) {
        let mut size = self.0.len() + 4096;
        loop {
            wire::width(size).expect(wire::LIMIT);
            let mut h = Vec::with_capacity(size);
            h.extend_from_slice(&self.0);
            h.resize(size, 0);
            let v = f(&mut h);
            if h[5] == 0 {
                h.truncate(h[4] as usize);
                return (Heap(h), v);
            }
            size *= 2;
        }
    }
    pub fn node(&mut self, tag: u32, data: &[u32]) -> u32 {
        let end = wire::width(self.0.len() + 4 + data.len()).expect(wire::LIMIT);
        let a = wire::width(self.0.len()).expect(wire::LIMIT);
        let n = wire::width(data.len()).expect(wire::LIMIT);
        self.0.extend([tag, n, a + 4, n]);
        self.0.extend(data);
        self.0[4] = end;
        a
    }
    fn number(&mut self, n: u64) -> u32 {
        let a = self.node(4, &[]);
        self.0[a as usize + 1] = n as u32;
        self.0[a as usize + 2] = (n >> 32) as u32;
        a
    }
    fn string(&mut self, s: &str) -> u32 {
        self.node(1, &s.bytes().map(u32::from).collect::<Vec<_>>())
    }
    pub fn input(&mut self, v: &Value) -> u32 {
        self.pack(v, 0)
    }
    fn pack(&mut self, v: &Value, depth: u32) -> u32 {
        // A well-formed value reaches Params fields at depth six.
        if depth > 6 {
            return 0;
        }
        match v {
            Value::Record(xs) | Value::List(xs) => {
                let items = xs
                    .iter()
                    .map(|x| self.pack(x, depth + 1))
                    .collect::<Vec<_>>();
                self.node(if matches!(v, Value::Record(_)) { 3 } else { 2 }, &items)
            }
            Value::Number(n) => self.number(k::cr_integer(n.to_bits()).unwrap()),
            _ => v.as_str().map_or(0, |s| self.string(s)),
        }
    }
    fn object(&mut self, fields: &[(&str, u32)]) -> u32 {
        let mut pairs = Vec::new();
        for &(name, a) in fields {
            pairs.extend([self.string(name), a])
        }
        self.node(3, &pairs)
    }
    pub fn entry(&mut self, e: &Entry) -> u32 {
        let mut pairs = Vec::new();
        for (key, v) in e.params.iter() {
            pairs.extend([self.string(key), self.string(v)])
        }
        let fields = [
            ("id", self.number(e.id)),
            ("name", self.string(&e.name)),
            ("url", self.string(&e.url)),
            ("tab", self.string(&e.tab)),
            ("params", self.node(3, &pairs)),
            ("fragment", self.string(&e.fragment)),
        ];
        self.object(&fields)
    }
    pub fn router(&mut self, r: &Router) -> u32 {
        let mut tabs = Vec::new();
        for t in &r.tabs {
            let entries = t.stack.iter().map(|e| self.entry(e)).collect::<Vec<_>>();
            let fields = [
                ("name", self.string(&t.name)),
                ("stack", self.node(2, &entries)),
            ];
            tabs.push(self.object(&fields));
        }
        let fields = [
            ("tab", self.string(&r.tab)),
            ("tabs", self.node(2, &tabs)),
            ("next", self.number(r.next)),
        ];
        self.object(&fields)
    }
    pub fn list(&self, a: u32) -> &[u32] {
        let a = a as usize;
        let i = self.0[a + 2] as usize;
        &self.0[i..i + self.0[a + 1] as usize]
    }
    pub fn text(&self, a: u32) -> String {
        bytes(self.list(a))
    }
    pub fn num(&self, a: u32) -> u64 {
        u64::from(self.0[a as usize + 1]) | (u64::from(self.0[a as usize + 2]) << 32)
    }
    pub fn value(&self, a: u32) -> Value {
        match self.0[a as usize] {
            1 => Value::str(&self.text(a)),
            2 => Value::list(self.list(a).iter().map(|&v| self.value(v)).collect()),
            3 => Value::record(self.list(a).iter().map(|&v| self.value(v)).collect()),
            4 => Value::Number(self.num(a) as f64),
            _ => panic!("missing K value {a}"),
        }
    }
    fn field(&self, a: u32, key: &str) -> u32 {
        self.list(a)
            .chunks_exact(2)
            .find(|x| self.text(x[0]) == key)
            .map_or(0, |x| x[1])
    }
    pub fn table(&self) -> Table {
        let rows = self.list(self.0[8])[0];
        Table {
            routes: self
                .list(rows)
                .iter()
                .map(|&row| {
                    let field = |name| self.field(row, name);
                    let parent = field("parent");
                    let pages = field("allowed_values");
                    exact_route::Route {
                        name: self.text(field("name")),
                        pattern: self.text(field("pattern")),
                        parent: (parent != 0).then(|| self.num(parent) as usize),
                        tab: self.0[field("tab") as usize] == 5,
                        notfound: self.0[field("notfound") as usize] == 5,
                        allowed_values: (pages != 0)
                            .then(|| self.list(pages).iter().map(|&s| self.text(s)).collect()),
                    }
                })
                .collect(),
        }
    }
    pub fn read_entry(&self, a: u32) -> Entry {
        Entry {
            id: self.num(self.field(a, "id")),
            name: self.text(self.field(a, "name")),
            url: self.text(self.field(a, "url")),
            tab: self.text(self.field(a, "tab")),
            fragment: self.text(self.field(a, "fragment")),
            params: self
                .list(self.field(a, "params"))
                .chunks_exact(2)
                .map(|x| (self.text(x[0]), self.text(x[1])))
                .collect(),
        }
    }
    pub fn read_router(&self, a: u32) -> Router {
        Router {
            tab: self.text(self.field(a, "tab")),
            next: self.num(self.field(a, "next")),
            tabs: self
                .list(self.field(a, "tabs"))
                .iter()
                .map(|&t| Tab {
                    name: self.text(self.field(t, "name")),
                    stack: self
                        .list(self.field(t, "stack"))
                        .iter()
                        .map(|&e| self.read_entry(e))
                        .collect(),
                })
                .collect(),
        }
    }
    pub fn run(&self, op: u32, v: u32, arg: u32, id: u64) -> (Self, u32) {
        self.work(|h| k::cr_run(op, v, arg, id, h).unwrap())
    }
}
