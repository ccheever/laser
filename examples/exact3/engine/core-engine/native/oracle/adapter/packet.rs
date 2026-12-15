use super::*;

#[derive(Default)]
pub(crate) struct Packet {
    pub words: Vec<u32>,
    pub edges: Vec<u32>,
    pub pool: Vec<u8>,
    pub ids: BTreeMap<u32, u32>,
    intern: BTreeMap<String, u32>,
}

impl Packet {
    pub fn new(nodes: BTreeSet<u32>) -> Self {
        let ids = nodes
            .into_iter()
            .enumerate()
            .map(|(i, node)| (node, u32::try_from((i + 1) * 32).unwrap()))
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
        let id = u32::try_from(self.pool.len()).unwrap();
        self.pool
            .extend(u32::try_from(s.len()).unwrap().to_le_bytes());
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
        row[5] = self.edges.len().try_into().unwrap();
        row[6] = children.len().try_into().unwrap();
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
        nodes.extend(
            d.parts
                .keys()
                .chain(d.roots.keys())
                .chain(d.ids.keys())
                .copied(),
        );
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
            if let Some(root) = d.roots.get(&node) {
                r[7] = root.kind + 1;
                r[8] = root.id.as_ref().map_or(0, |s| s.with_str(|s| p.text(s)));
                r[9] = root.popover as u32;
                r[10] = root.label.as_deref().map_or(0, |s| p.text(s));
                r[11] = p.text(&root.detents);
                r[25] = root.commanded as u32;
                r[26] = root.closes;
                r[27] = root.grabber;
            }
            if let Some((props, pressed)) = d.parts.get(&node) {
                r[12] = 1 + 2 * (*pressed as u32);
                r[13] = p.word(props, StringProperty::RoleTokens);
                r[14] = p.column(props, PropId::Popover);
                r[15] = p.column(props, PropId::ContextPopover);
                r[16] = p.word(props, StringProperty::Href);
                r[17] = p.column(props, PropId::Commandfor);
                r[18] = p.column(props, PropId::Popovertarget);
                r[19] = p.column(props, PropId::Popovertargetaction);
                r[20] = p.column(props, PropId::Command);
                if links.and_then(|l| l.dialog_part).is_some() {
                    r[21] = p.column(props, PropId::AlertPart);
                    r[12] += 4 * (props.flag(PropId::Destructive as u16) == Some(true)) as u32;
                }
            }
            if let Some((c, _)) = tables.sides.chrome_items.get(&u64::from(node)) {
                r[22] = p.at(c.route);
            }
            if let Some((_, s)) = tables.sides.texts.get(&u64::from(node)) {
                r[23] = p.text(s);
            }
            if let Some(s) = d.ids.get(&node) {
                r[24] = p.text(s);
            }
            p.words[at as usize..at as usize + 32].copy_from_slice(&r);
        }
        p
    }
}
