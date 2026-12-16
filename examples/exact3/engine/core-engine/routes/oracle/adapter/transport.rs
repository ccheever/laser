use exact_route::*;
use routes_k::route as k;

// Translate the typed loans to two consecutive slices. The route provider
// constructs, edits and releases its own value graph in the workspace.
#[derive(Default)]
struct Packet {
    words: Vec<u64>,
    text: Vec<u8>,
}
impl Packet {
    fn string(&mut self, s: &str) {
        self.words.push(s.len() as u64);
        self.text.extend_from_slice(s.as_bytes());
    }
    fn table(&mut self, t: &Table) {
        self.words.push(t.routes.len() as u64);
        for row in &t.routes {
            self.string(&row.name);
            self.string(&row.pattern);
            self.words.extend([
                row.parent.map_or(0, |v| v as u64 + 1),
                row.tab as _,
                row.notfound as _,
                row.allowed_values.is_some() as _,
            ]);
            if let Some(domain) = &row.allowed_values {
                self.words.push(domain.len() as _);
                for s in domain {
                    self.string(s);
                }
            }
        }
    }
    fn router(&mut self, r: &Router) {
        self.words.push(r.next);
        self.string(&r.tab);
        self.words.push(r.tabs.len() as _);
        for tab in &r.tabs {
            self.string(&tab.name);
            self.words.push(tab.stack.len() as _);
            for item in &tab.stack {
                self.words.push(item.id);
                self.string(&item.name);
                self.string(&item.url);
                self.string(&item.tab);
                self.string(&item.fragment);
                self.words.push(item.params.len() as _);
                for (key, value) in item.params.iter() {
                    self.string(key);
                    self.string(value);
                }
            }
        }
    }
    fn run(&self, op: u32) -> Packet {
        let mut size = super::route_capacity(
            2048usize
                .saturating_add(self.words.len().saturating_mul(48))
                .saturating_add(self.text.len().saturating_mul(12)),
        );
        let mut words = size / 8;
        let mut bytes = size / 4;
        loop {
            let mut answer = Packet {
                words: vec![0; words],
                text: vec![0; bytes],
            };
            match k::ce_routes_apply(
                op,
                &self.words,
                &self.text,
                &mut vec![0; size],
                &mut answer.words,
                &mut answer.text,
            )
            .unwrap()
            {
                2 => return answer,
                0 => {
                    let before = (size, words, bytes);
                    size = super::route_grow(size).unwrap_or(size);
                    words = super::route_grow(words).unwrap_or(words);
                    bytes = super::route_grow(bytes).unwrap_or(bytes);
                    assert_ne!(
                        before,
                        (size, words, bytes),
                        "route workspace exceeds the provider ABI"
                    );
                }
                _ => unreachable!("malformed typed route loan"),
            }
        }
    }
    fn as_router(&self) -> Router {
        let mut words = self.words.iter().copied();
        let mut bytes = self.text.as_slice();
        let mut word = || words.next().unwrap();
        let mut text = |n: u64| {
            let (s, rest) = bytes.split_at(n as usize);
            bytes = rest;
            String::from_utf8(s.to_vec()).unwrap()
        };
        let next = word();
        let tab = text(word());
        let mut tabs = Vec::new();
        for _ in 0..word() {
            let name = text(word());
            let mut stack = Vec::new();
            for _ in 0..word() {
                let id = word();
                let name = text(word());
                let url = text(word());
                let tab = text(word());
                let fragment = text(word());
                let params = (0..word()).map(|_| (text(word()), text(word()))).collect();
                stack.push(Entry {
                    id,
                    name,
                    url,
                    tab,
                    fragment,
                    params,
                });
            }
            tabs.push(Tab { name, stack });
        }
        Router { next, tab, tabs }
    }
}
#[derive(Default)]
pub(super) struct Args<'a> {
    pub op: u32,
    pub arg: &'a str,
    pub root: u64,
    pub queries: &'a [String],
    pub presentations: &'a [StackPresentation],
    pub splits: &'a [SplitSpec],
    pub width: u32,
    pub dual: bool,
    pub placeholder: bool,
}
impl Args<'_> {
    fn call(&self, t: &Table, r: &Router) -> Packet {
        let mut packet = Packet::default();
        packet
            .words
            .extend([self.width as u64, self.dual as _, self.placeholder as _]);
        packet.string(self.arg);
        packet.words.extend([self.root, self.queries.len() as u64]);
        for q in self.queries {
            packet.string(q);
        }
        packet.words.push(self.presentations.len() as _);
        packet
            .words
            .extend(self.presentations.iter().map(|&p| p as u64));
        packet.words.push(self.splits.len() as _);
        for s in self.splits {
            packet
                .words
                .extend([s.route as u64, s.width as _, s.min_width as _]);
        }
        packet.table(t);
        packet.router(r);
        packet.run(self.op)
    }
    pub(super) fn change(&self, t: &Table, r: &Router) -> Router {
        self.call(t, r).as_router()
    }
    pub(super) fn project(&self, t: &Table, r: &Router) -> Vec<u64> {
        self.call(t, r).words
    }
}
