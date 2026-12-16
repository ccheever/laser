use laser_style as k;

// K supplies capacities, cursors, payload slots and all topology edits.
#[derive(Debug, Default)]
struct Graph {
    head: [u32; 4],
    records: Vec<u64>,
    index: Vec<u64>,
    edges: Vec<u32>,
    roots: Vec<u32>,
}
fn graph_error(code: u32, id: u32) -> String {
    let mut buf = [0; 64];
    let n = k::ks_tree_error(code, id, &mut buf).unwrap();
    std::str::from_utf8(&buf[..n as usize]).unwrap().into()
}
impl Graph {
    fn resize(&mut self, code: u32, i: usize) {
        match code {
            8 => self.records.resize(i, 0),
            9 => self.index.resize(i, 0),
            10 => self.edges.resize(i, 0),
            11 => self.roots.resize(i, 0),
            _ => panic!("invalid graph backing"),
        }
    }
    fn record(&self, i: usize) -> k::KsStyleNode {
        k::ks_tree_node(i.try_into().unwrap(), &self.records).unwrap()
    }
    fn push(&mut self, tag: u32, id: u32, kind: u32, kids: &[u32]) -> Result<(u32, usize), String> {
        let op = k::KsStyleOp {
            tag,
            id,
            kind,
            count: kids.len().try_into().unwrap(),
            ..Default::default()
        };
        loop {
            let value = k::ks_tree_apply(
                &op,
                kids,
                &mut self.head,
                &mut self.records,
                &mut self.index,
                &mut self.edges,
                &mut self.roots,
            )
            .unwrap();
            let (code, i) = ((value >> 32) as u32, value as u32 as usize);
            match code {
                8..=11 => self.resize(code, i),
                1..=5 => return Ok((code, i)),
                6 | 7 => return Err(graph_error(code, id)),
                _ => panic!("invalid graph backing"),
            }
        }
    }
    fn get(&self, id: u32) -> Option<k::KsStyleNodeRef> {
        let v = k::ks_tree_view(id, &self.head, &self.records, &self.index, &self.roots).unwrap();
        (v.tree != 0).then_some(v)
    }
    fn slot(&self, id: u32) -> Option<usize> {
        self.get(id).map(|v| v.idx as usize)
    }
    fn parent(&self, idx: usize) -> Option<usize> {
        self.record(idx).parent.checked_sub(1).map(|i| i as usize)
    }
    fn children(&self, idx: usize) -> &[u32] {
        let v = k::ks_tree_range(idx.try_into().unwrap(), &self.records, &self.edges).unwrap();
        let start = v as u32 as usize;
        &self.edges[start..start + (v >> 32) as usize]
    }
    fn order(&self) -> Vec<usize> {
        let mut stack = Vec::new();
        let mut state = [0; 2];
        let mut out = Vec::new();
        loop {
            let v = k::ks_tree_next(
                &self.head,
                &self.records,
                &self.index,
                &self.edges,
                &self.roots,
                &mut state,
                &mut stack,
            )
            .unwrap();
            match v >> 32 {
                8 => stack.resize(v as u32 as usize, 0),
                0 if v == 0 => return out,
                0 => out.push(v as usize - 1),
                _ => panic!("invalid stack backing"),
            }
        }
    }
    fn matches(text: Option<&str>, key: &str) -> bool {
        k::ks_tree_matches(
            text.is_some(),
            text.unwrap_or("").as_bytes(),
            key.as_bytes(),
        )
        .unwrap()
    }
}

impl Clone for Graph {
    fn clone(&self) -> Self {
        let mut dest = Self::default();
        loop {
            let step = k::ks_tree_snapshot(
                &self.head,
                &self.records,
                &self.edges,
                &self.roots,
                &mut dest.head,
                &mut dest.records,
                &mut dest.index,
                &mut dest.edges,
                &mut dest.roots,
            )
            .unwrap();
            let code = (step >> 32) as u32;
            if code == 1 {
                return dest;
            }
            dest.resize(code, step as u32 as usize);
        }
    }
}
