pub mod facts;
pub mod k {
    include!(concat!(env!("OUT_DIR"), "/query.rs"));
}
use exact_plan::{NodesRow, Plan};
use facts::Facts;
pub use facts::{key, NONE};

pub fn domain(closed: bool, themed: &[u32]) -> u32 {
    k::cp_sites_domain(closed, themed).unwrap()
}

pub fn word(s: &str) -> u32 {
    k::cp_sites_word(s.as_bytes()).unwrap()
}

pub fn plan(p: &Plan, op: u32) -> u32 {
    Facts::new(p, None, &[], None, false).scalar(op, 0, 0, 0)
}

pub fn row(p: &Plan, n: &NodesRow, op: u32, a: u32, b: u32) -> u32 {
    if matches!(op, 4 | 6 | 11) && n.arm.is_none() {
        let mut local = Facts::local(p, n);
        if let Some(parent) = n.parent {
            local.data[38] = p.node(parent).node_type.into();
        }
        let result = local.scalar(op, 0, a, b);
        return if op == 11 && result != NONE {
            n.parent.unwrap().0
        } else {
            result
        };
    }
    if matches!(op, 24 | 26) {
        if let Some((view, _)) = Facts::branch(p, n, op == 26, op == 24) {
            return view.scalar(op, 0, a, b);
        }
    }
    let (facts, id) = match op {
        5 | 12..=22 | 29 => (Facts::local(p, n), 0),
        23 => Facts::tag_view(p, n),
        _ => (
            Facts::new(p, Some(*n), &[], (op == 24).then_some(*n), op == 26),
            p.nodes.len() as u32,
        ),
    };
    facts.scalar(op, id, a, b)
}
impl Facts<'_> {
    pub fn scalar(&self, op: u32, id: u32, a: u32, b: u32) -> u32 {
        let mut dst = [0];
        let rc = k::cp_sites_query(&self.data, self.code, op, id, a, b, &mut dst).unwrap();
        assert_eq!(rc, 0, "sites op {op} node {id}");
        dst[0]
    }
    pub fn run(&self, op: u32, id: u32, a: u32, b: u32, cap: usize) -> Vec<u32> {
        let mut dst = vec![0; cap.max(1)];
        loop {
            let rc = k::cp_sites_query(&self.data, self.code, op, id, a, b, &mut dst).unwrap();
            match rc {
                0 => return dst,
                2 => dst.resize(dst.len() * 2, 0),
                other => panic!("op {op} id {id} status {other}"),
            }
        }
    }
}

// Project only the addressed node for commands that do not follow links.
// Map its declaration to 0 and preserve parent and arm presence using
// in-range indices into the two unused neighbour records. Binding indices
// are relative to the node's span. Code and string ids stay global.
impl<'p> Facts<'p> {
    pub fn local(p: &'p Plan, n: &NodesRow) -> Self {
        let mut d = vec![0; 26];
        for i in 0..11 {
            d[2 * i + 1] = 26;
        }
        d[0] = 2;
        d[2] = n.bindings.len;
        d[3] = 50;
        d[4] = 1;
        d[5] = 46;
        d[6] = 1;
        d[7] = 47;
        d[16] = n.handlers.len;
        d[22] = (p.surface == "terminal") as u32;
        d[23] = p.strings.len().try_into().unwrap();
        d[24] = NONE;
        d[25] = crate::IMAGE_NODES as u32;
        d.extend([
            n.parent.map_or(NONE, |_| 1),
            n.arm.map_or(NONE, |_| 0),
            n.node_type as u32,
            0,
            n.bindings.len,
            0,
            n.handlers.len,
            0,
            0,
            0,
        ]);
        d.extend([NONE, NONE, 0, 0, 0, 0, 0, 0, 0, 0]);
        d.extend([0, NONE, NONE, 0]);
        Self::bindings(
            &mut d,
            p,
            n.bindings.iter().map(|b| p.binding(b)),
            None,
            false,
        );
        d[17] = d.len().try_into().unwrap();
        d.extend(n.handlers.iter().map(|id| p.handler(id).event as u32));
        Self {
            data: d,
            code: &p.code,
        }
    }

    // Borrow only the parent-linked rows for a plain tree. Keep the
    // permanent plan IDs alongside the dense projection for callbacks.
    // Arms may depend on component tables, so use the full view for them.
    pub fn branch(
        p: &'p Plan,
        n: &NodesRow,
        domains: bool,
        plain: bool,
    ) -> Option<(Self, Vec<u32>)> {
        let mut rows = vec![*n];
        let mut ids = vec![NONE];
        loop {
            let at = rows.last().unwrap();
            if at.arm.is_some() || rows.len() > p.nodes.len() + 1 {
                return None;
            }
            let Some(parent) = at.parent else { break };
            ids.push(parent.0);
            rows.push(p.node(parent));
        }
        let mut d = vec![0; 26];
        for i in 0..11 {
            d[2 * i + 1] = 26;
        }
        d[0] = rows.len().try_into().unwrap();
        d[22] = (p.surface == "terminal") as u32;
        d[23] = p.strings.len().try_into().unwrap();
        d[24] = NONE;
        d[25] = crate::IMAGE_NODES as u32;
        for (i, row) in rows.iter().enumerate() {
            d.extend([
                row.parent.map_or(NONE, |_| i as u32 + 1),
                NONE,
                row.node_type as u32,
                d[2],
                row.bindings.len,
                d[16],
                row.handlers.len,
                0,
                0,
                0,
            ]);
            d[2] += row.bindings.len;
            d[16] += row.handlers.len;
        }
        d[3] = d.len().try_into().unwrap();
        Self::bindings(
            &mut d,
            p,
            rows.iter()
                .flat_map(|row| row.bindings.iter().map(|j| p.binding(j))),
            plain.then_some(*n),
            domains,
        );
        d[17] = d.len().try_into().unwrap();
        d.extend(
            rows.iter()
                .flat_map(|row| row.handlers.iter().map(|id| p.handler(id).event as u32)),
        );
        Some((
            Self {
                data: d,
                code: &p.code,
            },
            ids,
        ))
    }

    // Only the K tag iterator can request a view of inherited styles.
    pub fn tag_view(p: &'p Plan, n: &NodesRow) -> (Self, u32) {
        let local = Self::local(p, n);
        if local.scalar(27, 0, 0, 0) == NONE {
            (local, 0)
        } else if let Some((view, _)) = Self::branch(p, n, false, false) {
            (view, 0)
        } else {
            (
                Self::new(p, Some(*n), &[], None, false),
                p.nodes.len() as u32,
            )
        }
    }
}

pub fn diagnostic(kind: u32, name: &str) -> String {
    let mut dst = vec![0; name.len() + 24];
    let len = k::cp_sites_diagnostic(kind, name.as_bytes(), &mut dst).unwrap();
    assert_ne!(len, NONE);
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
