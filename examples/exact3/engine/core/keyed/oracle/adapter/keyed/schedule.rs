//! Place a repeated child interval in a validated, acyclic declaration tree.
//! Adapter: the mount order, the narrowest common interval, the forest's
//! grouping, lookup and walk are K's (keyed/schedule.lsrk). Rust numbers
//! the caller's ids densely, keeps the grouped sites for `children`'s slice
//! and evaluates the walk's arm functions.
use alloc::{collections::BTreeMap, vec, vec::Vec};
#[derive(Clone, Copy)]
pub struct Interval<I> {
    pub parent: I,
    pub first: u32,
    last: u32,
}
fn ok(code: u32) {
    assert_eq!(code, 0, "K schedule status");
}
impl<I: Copy + Eq> Interval<I> {
    pub fn new(sites: impl Iterator<Item = (Option<I>, u32)>) -> Option<Self> {
        let mut parent = None;
        let mut words = Vec::new();
        for (p, order) in sites {
            if words.is_empty() {
                parent = p;
            }
            words.extend([u64::from(p.is_some()), u64::from(order)]);
        }
        let mut res = [0u64; 3];
        ok(core_k::core_keyed_interval(&words, &mut res).unwrap());
        Some(Self {
            parent: parent.filter(|_| res[0] != 0)?,
            first: res[1] as u32,
            last: res[2] as u32,
        })
    }
    /// The narrowest child interval containing every declaration. Ascending
    /// from a child keeps its order at each candidate ancestor.
    pub fn common(
        sites: impl Iterator<Item = (Option<I>, u32)>,
        parent: impl Fn(I) -> (Option<I>, u32),
    ) -> Option<Self>
    where
        I: Ord,
    {
        // Each site's ancestors, numbered as met, with their parent and order.
        let sites: Vec<_> = sites.collect();
        let mut ids = BTreeMap::<I, u64>::new();
        let mut nodes = Vec::<I>::new();
        let mut ups = Vec::<(Option<I>, u32)>::new();
        for (node, _) in &sites {
            let mut node = *node;
            while let Some(id) = node {
                if ids.contains_key(&id) {
                    break;
                }
                ids.insert(id, nodes.len() as u64);
                nodes.push(id);
                let up = parent(id);
                ups.push(up);
                node = up.0;
            }
        }
        let pack = |n: Option<I>| n.map_or(0, |n| ids[&n] + 1);
        let site_words: Vec<u64> = sites
            .iter()
            .flat_map(|(n, o)| [pack(*n), u64::from(*o)])
            .collect();
        let tree: Vec<u64> = ups
            .iter()
            .flat_map(|(n, o)| [pack(*n), u64::from(*o)])
            .collect();
        let mut work = vec![0u64; 3 * nodes.len()];
        let mut res = [0u64; 3];
        ok(core_k::core_keyed_common(&site_words, &tree, &mut work, &mut res).unwrap());
        (res[0] != 0).then(|| Self {
            parent: nodes[res[0] as usize - 1],
            first: res[1] as u32,
            last: res[2] as u32,
        })
    }
    pub fn map<T>(self, id: impl FnOnce(I) -> T) -> Interval<T> {
        Interval {
            parent: id(self.parent),
            first: self.first,
            last: self.last,
        }
    }
    pub fn contains(&self, parent: Option<I>, order: u32) -> bool {
        // The host compares the parents; K the orders.
        let span = [1, u64::from(self.first), u64::from(self.last)];
        let parent = u64::from(parent == Some(self.parent));
        core_k::core_keyed_contains(&span, parent, u64::from(order)).unwrap()
    }
}
pub fn schedule<I: Copy + Ord>(
    nodes: impl Iterator<Item = (I, Option<I>, u32)>,
    span: Option<Interval<I>>,
) -> (Vec<I>, Option<(I, usize)>) {
    // Ids numbered in their order keep the siblings' order.
    let nodes: Vec<_> = nodes.collect();
    let mut ids = BTreeMap::new();
    for (id, parent, _) in &nodes {
        ids.insert(*id, 0u64);
        if let Some(p) = parent {
            ids.insert(*p, 0);
        }
    }
    if let Some(s) = span {
        ids.insert(s.parent, 0);
    }
    let mut by = Vec::with_capacity(ids.len());
    for (k, (id, v)) in ids.iter_mut().enumerate() {
        *v = k as u64;
        by.push(*id);
    }
    let mut words = Vec::with_capacity(3 * nodes.len());
    for (id, parent, order) in &nodes {
        words.extend([
            ids[id],
            parent.map_or(0, |p| ids[&p] + 1),
            u64::from(*order),
        ]);
    }
    let span_words = span.map_or([0; 3], |s| {
        [ids[&s.parent] + 1, u64::from(s.first), u64::from(s.last)]
    });
    let n = nodes.len() as u32;
    let mut work = vec![0u64; core_k::core_keyed_schedule_words(n).unwrap() as usize];
    let mut order = vec![0u64; nodes.len()];
    let mut res = [0u64; 3];
    ok(core_k::core_keyed_schedule(&words, &span_words, &mut work, &mut order, &mut res).unwrap());
    let placed = order[..res[0] as usize]
        .iter()
        .map(|k| by[*k as usize])
        .collect();
    let marker = span
        .filter(|_| res[1] != 0)
        .map(|s| (s.parent, res[2] as usize));
    (placed, marker)
}

/// A declaration contributes to its parent node or, for an arm root, its arm.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum Group {
    Node(u32),
    Arm(u32),
}
#[derive(Clone, Copy)]
pub enum Site {
    Node(u32),
    Branch(u32),
    Use(u32),
    Slot(u32),
}
#[derive(Clone, Copy)]
pub struct Place {
    pub arm: Option<u32>,
    pub parent: Option<u32>,
    pub order: u32,
}
fn packed(p: &Place) -> [u64; 3] {
    [
        p.arm.map_or(0, |a| u64::from(a) + 1),
        p.parent.map_or(0, |a| u64::from(a) + 1),
        u64::from(p.order),
    ]
}
fn group_key(g: Group) -> u64 {
    match g {
        Group::Node(n) => u64::from(n),
        Group::Arm(a) => 1 << 32 | u64::from(a),
    }
}
pub struct Topology {
    /// K's sorted sites: group, order, kind<<32|index.
    words: Vec<u64>,
    /// The same sites for `children`'s slices.
    sites: Vec<(u32, Site)>,
    pub root: Group,
}
impl Topology {
    pub fn new(
        span: Interval<u32>,
        nodes: &[Place],
        regions: &[Place],
    ) -> Result<Self, &'static str> {
        Self::with_uses(span, nodes, regions, &[], &[], &[])
    }
    pub fn with_uses(
        span: Interval<u32>,
        nodes: &[Place],
        regions: &[Place],
        uses: &[Place],
        slots: &[Place],
        skip_regions: &[bool],
    ) -> Result<Self, &'static str> {
        let root = Group::Node(span.parent);
        let part = |ps: &[Place]| ps.iter().flat_map(packed).collect::<Vec<u64>>();
        let skip: Vec<u64> = skip_regions.iter().map(|s| u64::from(*s)).collect();
        let span_words = [
            u64::from(span.parent) + 1,
            u64::from(span.first),
            u64::from(span.last),
        ];
        let size = core_k::core_keyed_topology_words(
            nodes.len() as u32,
            regions.len() as u32,
            uses.len() as u32,
            slots.len() as u32,
        )
        .unwrap();
        let mut words = vec![0u64; size as usize];
        let mut res = [0u64; 1];
        let code = core_k::core_keyed_topology(
            &span_words,
            &part(nodes),
            &part(regions),
            &part(uses),
            &part(slots),
            &skip,
            &mut words,
            &mut res,
        )
        .unwrap();
        match code {
            0 => {}
            1 => return Err("regions.container"),
            _ => panic!("K topology status {code}"),
        }
        let count = res[0] as usize;
        words.truncate(3 * count);
        let sites = words
            .chunks(3)
            .map(|w| {
                let index = w[2] as u32;
                let site = match w[2] >> 32 {
                    0 => Site::Node(index),
                    1 => Site::Branch(index),
                    2 => Site::Use(index),
                    _ => Site::Slot(index),
                };
                (w[1] as u32, site)
            })
            .collect();
        Ok(Self { words, sites, root })
    }
    pub fn children(&self, group: Group) -> &[(u32, Site)] {
        let mut res = [0u64; 2];
        let count = self.sites.len() as u32;
        ok(core_k::core_keyed_children(&self.words, count, group_key(group), &mut res).unwrap());
        &self.sites[res[0] as usize..res[1] as usize]
    }
    pub fn descendants(
        &self,
        arms: impl Fn(u32) -> core::ops::Range<u32>,
    ) -> Result<Vec<u32>, &'static str> {
        self.descendants_with_uses(arms, |_| (None, None))
    }
    pub fn descendants_with_uses(
        &self,
        arms: impl Fn(u32) -> core::ops::Range<u32>,
        use_arms: impl Fn(u32) -> (Option<u32>, Option<u32>),
    ) -> Result<Vec<u32>, &'static str> {
        // Each branch's and use's arms, asked of the caller up front.
        let (mut regions, mut uses) = (0usize, 0usize);
        for (_, site) in &self.sites {
            match *site {
                Site::Branch(i) => regions = regions.max(i as usize + 1),
                Site::Use(i) => uses = uses.max(i as usize + 1),
                _ => {}
            }
        }
        let mut branches = vec![0u64; 2 * regions];
        let mut used = vec![0u64; 2 * uses];
        let mut most = 0u64;
        for (_, site) in &self.sites {
            match *site {
                Site::Branch(i) => {
                    let r = arms(i);
                    let i = i as usize;
                    branches[2 * i] = u64::from(r.start);
                    branches[2 * i + 1] = u64::from(r.end.saturating_sub(r.start));
                }
                Site::Use(i) => {
                    let (d, s) = use_arms(i);
                    let i = i as usize;
                    used[2 * i] = d.map_or(0, |a| u64::from(a) + 1);
                    used[2 * i + 1] = s.map_or(0, |a| u64::from(a) + 1);
                    most = most.max(used[2 * i]).max(used[2 * i + 1]);
                }
                _ => {}
            }
        }
        let count = self.sites.len() as u32;
        let mut room = core_k::core_keyed_walk_words(count, most as u32).unwrap() as usize;
        let mut found = vec![0u64; self.sites.len()];
        loop {
            let mut work = vec![0u64; room];
            let mut res = [0u64; 1];
            let code = core_k::core_keyed_walk(
                &self.words,
                count,
                group_key(self.root),
                &branches,
                &used,
                most as u32,
                &mut work,
                &mut found,
                &mut res,
            )
            .unwrap();
            match code {
                0 => return Ok(found[..res[0] as usize].iter().map(|n| *n as u32).collect()),
                2 => return Err("regions.depth"),
                // The stack or the nodes found need more room: grow and walk again.
                11 => {
                    room *= 2;
                    let more = found.len().max(1) * 2;
                    found.resize(more, 0);
                }
                _ => panic!("K walk status {code}"),
            }
        }
    }
}
