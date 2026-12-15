// Appended to a scratch copy of src/keyed/schedule.rs as a child module
// while the plan and region crates' tests run. The copy renames `schedule`,
// `Interval::common`, `Topology::with_uses` and
// `Topology::descendants_with_uses` `*_original`, unchanged; these wrappers
// call them and record what keyed/schedule.lsrk is given and what Rust
// returned. Ids are numbered densely in their order (a node's), as the
// adapter numbers them; an optional id is packed as id+1.
//
// 3 schedule: node count, span (3), ids placed, marker placed, ids before
// the marker, nodes (id, parent, order), the ids placed.
// 4 common: site count, node count, interval (3), sites (parent, order),
// nodes (parent, order).
// 5 with_uses: node, region, use, slot and skip counts, span (3), status,
// site count, the places (arm, parent, order) and skips, then the sorted
// sites (group, order, kind<<32|index).
// 6 descendants: site count, root, region and use counts, arm count,
// status, found count, the sites, each region's (first arm, count), each
// use's (definition arm, slot arm), the nodes found.
use super::*;
extern crate std;
use alloc::{collections::BTreeMap, vec, vec::Vec};
use std::io::Write;

const LOG: &str = "K_KEYED_LOG_PATH";
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn flush(words: &[u64]) {
    let _guard = LOCK.lock();
    let bytes: Vec<u8> = words.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(LOG).unwrap();
    f.write_all(&bytes).unwrap();
}
fn status(r: &Result<(), &'static str>) -> u64 {
    match r {
        Ok(()) => 0,
        Err("regions.container") => 1,
        Err("regions.depth") => 2,
        Err(_) => 99,
    }
}
fn place(p: &Place) -> [u64; 3] {
    [p.arm.map_or(0, |a| u64::from(a) + 1), p.parent.map_or(0, |a| u64::from(a) + 1), u64::from(p.order)]
}
fn site(s: Site) -> u64 {
    match s {
        Site::Node(i) => u64::from(i),
        Site::Branch(i) => 1 << 32 | u64::from(i),
        Site::Use(i) => 2 << 32 | u64::from(i),
        Site::Slot(i) => 3 << 32 | u64::from(i),
    }
}
fn group(g: Group) -> u64 {
    match g {
        Group::Node(n) => u64::from(n),
        Group::Arm(a) => 1 << 32 | u64::from(a),
    }
}

pub fn schedule<I: Copy + Ord>(
    nodes: impl Iterator<Item = (I, Option<I>, u32)>,
    span: Option<Interval<I>>,
) -> (Vec<I>, Option<(I, usize)>) {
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
    for (k, v) in ids.values_mut().enumerate() {
        *v = k as u64;
    }
    let (order, marker) = schedule_original(nodes.iter().copied(), span);
    let mut w = vec![3, nodes.len() as u64];
    match span {
        Some(s) => w.extend([ids[&s.parent] + 1, u64::from(s.first), u64::from(s.last)]),
        None => w.extend([0, 0, 0]),
    }
    w.extend([order.len() as u64, u64::from(marker.is_some()), marker.map_or(0, |m| m.1 as u64)]);
    for (id, parent, at) in &nodes {
        w.extend([ids[id], parent.map_or(0, |p| ids[&p] + 1), u64::from(*at)]);
    }
    w.extend(order.iter().map(|id| ids[id]));
    flush(&w);
    (order, marker)
}

impl<I: Copy + Eq> Interval<I> {
    pub fn common(
        sites: impl Iterator<Item = (Option<I>, u32)>,
        parent: impl Fn(I) -> (Option<I>, u32),
    ) -> Option<Self>
    where
        I: Ord,
    {
        let sites: Vec<_> = sites.collect();
        let mut ids = BTreeMap::<I, usize>::new();
        let mut tree = Vec::<(Option<I>, u32)>::new();
        for (node, _) in &sites {
            let mut node = *node;
            while let Some(id) = node {
                if ids.contains_key(&id) {
                    break;
                }
                ids.insert(id, tree.len());
                let up = parent(id);
                tree.push(up);
                node = up.0;
            }
        }
        let result = Self::common_original(sites.iter().copied(), &parent);
        let pack = |n: Option<I>| n.map_or(0, |n| ids[&n] as u64 + 1);
        let mut w = vec![4, sites.len() as u64, tree.len() as u64];
        match result {
            Some(s) => w.extend([ids[&s.parent] as u64 + 1, u64::from(s.first), u64::from(s.last)]),
            None => w.extend([0, 0, 0]),
        }
        for (node, order) in &sites {
            w.extend([pack(*node), u64::from(*order)]);
        }
        for (node, order) in &tree {
            w.extend([pack(*node), u64::from(*order)]);
        }
        flush(&w);
        result
    }
}

impl Topology {
    pub fn with_uses(
        span: Interval<u32>,
        nodes: &[Place],
        regions: &[Place],
        uses: &[Place],
        slots: &[Place],
        skip_regions: &[bool],
    ) -> Result<Self, &'static str> {
        let result = Self::with_uses_original(span, nodes, regions, uses, slots, skip_regions);
        let mut w = vec![
            5,
            nodes.len() as u64,
            regions.len() as u64,
            uses.len() as u64,
            slots.len() as u64,
            skip_regions.len() as u64,
            u64::from(span.parent) + 1,
            u64::from(span.first),
            u64::from(span.last),
            status(&result.as_ref().map(|_| ()).map_err(|e| *e)),
        ];
        let table = table(result.as_ref().ok());
        w.push(table.len() as u64 / 3);
        for part in [nodes, regions, uses, slots] {
            for p in part {
                w.extend(place(p));
            }
        }
        w.extend(skip_regions.iter().map(|s| u64::from(*s)));
        w.extend(table);
        flush(&w);
        result
    }

    pub fn descendants_with_uses(
        &self,
        arms: impl Fn(u32) -> core::ops::Range<u32>,
        use_arms: impl Fn(u32) -> (Option<u32>, Option<u32>),
    ) -> Result<Vec<u32>, &'static str> {
        let table = table(Some(self));
        let (mut regions, mut uses) = (0, 0);
        for sites in self.groups.values() {
            for (_, s) in sites {
                match *s {
                    Site::Branch(i) => regions = regions.max(i + 1),
                    Site::Use(i) => uses = uses.max(i + 1),
                    _ => {}
                }
            }
        }
        let mut branches = vec![0u64; 2 * regions as usize];
        let mut used = vec![0u64; 2 * uses as usize];
        let mut most = 0;
        for sites in self.groups.values() {
            for (_, s) in sites {
                match *s {
                    Site::Branch(i) => {
                        let r = arms(i);
                        branches[2 * i as usize] = u64::from(r.start);
                        branches[2 * i as usize + 1] = u64::from(r.end - r.start);
                    }
                    Site::Use(i) => {
                        let (d, s) = use_arms(i);
                        used[2 * i as usize] = d.map_or(0, |a| u64::from(a) + 1);
                        used[2 * i as usize + 1] = s.map_or(0, |a| u64::from(a) + 1);
                        most = most.max(used[2 * i as usize]).max(used[2 * i as usize + 1]);
                    }
                    _ => {}
                }
            }
        }
        let result = self.descendants_with_uses_original(&arms, &use_arms);
        let found = result.as_ref().map_or(&[][..], |v| v.as_slice());
        let mut w = vec![
            6,
            table.len() as u64 / 3,
            group(self.root),
            u64::from(regions),
            u64::from(uses),
            most,
            status(&result.as_ref().map(|_| ()).map_err(|e| *e)),
            found.len() as u64,
        ];
        w.extend(table);
        w.extend(branches);
        w.extend(used);
        w.extend(found.iter().map(|n| u64::from(*n)));
        flush(&w);
        result
    }
}

fn table(t: Option<&Topology>) -> Vec<u64> {
    let mut out = Vec::new();
    if let Some(t) = t {
        for (g, sites) in &t.groups {
            for (order, s) in sites {
                out.extend([group(*g), u64::from(*order), site(*s)]);
            }
        }
    }
    out
}
