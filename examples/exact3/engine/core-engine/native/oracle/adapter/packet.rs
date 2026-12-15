use super::*;

#[derive(Default)]
pub(crate) struct Packet {
    pub words: Vec<u32>,
    pub edges: Vec<u32>,
    pub pool: Vec<u8>,
    pub ids: BTreeMap<u32, u32>,
    pub overflow: bool,
    intern: BTreeMap<String, u32>,
}

pub const CAPACITY: &str = "link transfer exceeds scene capacity";

pub fn fits(base: usize, count: usize) -> bool {
    base.checked_add(count)
        .is_some_and(|end| u32::try_from(end).is_ok())
}

impl Packet {
    pub fn check(&self) -> Result<(), String> {
        if self.overflow {
            Err(CAPACITY.into())
        } else {
            Ok(())
        }
    }
    fn reserve_text(&mut self, count: usize) -> bool {
        if !count
            .checked_add(4)
            .is_some_and(|n| fits(self.pool.len(), n))
        {
            self.overflow = true;
            return false;
        }
        true
    }

    pub fn new(nodes: BTreeSet<u32>) -> Self {
        if nodes.len() >= (u32::MAX / 32) as usize {
            return Self {
                overflow: true,
                ..Self::default()
            };
        }
        let ids = nodes
            .into_iter()
            .enumerate()
            .map(|(i, node)| (node, ((i + 1) * 32) as u32))
            .collect::<BTreeMap<_, _>>();
        Self {
            words: vec![0; (ids.len() + 1) * 32],
            ids,
            pool: vec![0, 0],
            ..Self::default()
        }
    }
    pub fn at(&self, node: u32) -> u32 {
        self.ids.get(&node).copied().unwrap_or(0)
    }
    pub fn text(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.intern.get(s) {
            return id;
        }
        if !self.reserve_text(s.len()) {
            return 0;
        }
        let id = self.pool.len() as u32;
        self.pool.extend((s.len() as u32).to_le_bytes());
        self.pool.extend(s.as_bytes());
        self.intern.insert(s.into(), id);
        id
    }
    pub fn read(&self, id: u32) -> &str {
        if id < 2 {
            return "";
        }
        let p = &self.pool[id as usize..];
        let n = u32::from_le_bytes(p[..4].try_into().unwrap()) as usize;
        std::str::from_utf8(&p[4..4 + n]).unwrap()
    }
    pub fn word(&mut self, p: &Properties, key: StringProperty) -> u32 {
        p.string(key).map_or(0, |s| s.with_str(|v| self.text(v)))
    }
    pub fn column(&mut self, p: &Properties, key: PropId) -> u32 {
        match p.carried().as_ref().and_then(|c| c.get(key as u16)) {
            Some(Value::Str(s)) => s.with_str(|v| self.text(v)),
            Some(_) => 1,
            None => 0,
        }
    }
    pub fn children(&mut self, row: &mut [u32], children: &[u32]) {
        if !fits(self.edges.len(), children.len()) {
            self.overflow = true;
            return;
        }
        row[5] = self.edges.len() as u32;
        row[6] = children.len() as u32;
        for &c in children {
            self.edges.push(self.at(c));
        }
    }
    pub fn dialogs(
        d: &Dialogs,
        tables: &exact_scene::Tables,
        links: Option<NativeTables>,
        numbers: &NodeNumbers,
        rows: &PublishedRows,
        reader: &ReaderProjection,
    ) -> Self {
        let mut nodes = BTreeSet::new();
        for item in &tables.items {
            nodes.insert(item.node.node);
            nodes.extend(item.children.iter().copied());
        }
        nodes.extend(d.roots.keys().copied());
        for (c, _) in tables.sides.chrome_items.values() {
            nodes.extend([c.node, c.route]);
        }
        let mut p = Self::new(nodes);
        for (node, at) in p.ids.clone() {
            let mut r = [0; 32];
            r[0] = node;
            if let Some(row) = reader.resolve(node).and_then(|id| reader.get(id)) {
                r[1] = row
                    .layout
                    .and_then(|l| l.parent)
                    .and_then(|id| reader.get(id))
                    .map_or(0, |n| p.at(n.number));
                r[2] = row
                    .properties
                    .string(StringProperty::NavigationKey)
                    .is_some() as u32;
            }
            if let Some(item) = numbers
                .id(node)
                .and_then(|id| rows.index(id))
                .and_then(|i| tables.items.get(i))
            {
                r[3] = item.node.node;
                r[4] = item.node.kind + 1;
                p.children(&mut r, &item.children);
            }
            if let Some((c, _)) = tables.sides.chrome_items.get(&u64::from(node)) {
                r[22] = p.at(c.route);
            }
            if let Some((_, s)) = tables.sides.texts.get(&u64::from(node)) {
                r[23] = p.text(s);
            }
            p.words[at as usize..at as usize + 32].copy_from_slice(&r);
            if let Some(v) = d.roots.get(node) {
                v.attach(
                    &mut p,
                    at as usize,
                    links.and_then(|l| l.dialog_part).is_some(),
                );
            }
        }
        p
    }
}

#[test]
fn packet_capacity() {
    let mut p = Packet::new(Default::default());
    let max = u32::MAX as usize;
    assert!(fits(max - 1, 1));
    assert!(!fits(max, 1));
    assert!(p.reserve_text(max - 6));
    assert!(!p.reserve_text(max - 5));
    assert_eq!(
        p.check().unwrap_err(),
        "link transfer exceeds scene capacity"
    );
    assert!(!p.reserve_text(usize::MAX));
    assert_eq!(p.pool.len(), 2);
}
