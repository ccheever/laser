use contract_syntax::{Expanded, File, Node};
use exact_scene::{Role, Snapshot};
use std::collections::BTreeSet;

/// Scroller live-offset lookup matching `Snapshot::hit`.
pub type Offset<'a> = &'a dyn Fn(u32) -> (f32, f32);

// Explicit V13 receipt scope printed for hostless scene checks.
include!("scope.rs");

#[derive(Clone, Debug, PartialEq)]
pub struct OccludedControl {
    pub node: u32,
    pub bounds: (f32, f32, f32, f32),
    pub hits_observed: Vec<Option<u32>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReachabilityReport {
    pub scope: &'static str,
    pub checked_controls: usize,
    pub occluded: Vec<OccludedControl>,
}

impl ReachabilityReport {
    pub fn passed(&self) -> bool {
        vfy::vfy_passed(self.occluded.len() as u64).unwrap()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusReport {
    pub scope: &'static str,
    pub violations: Vec<String>,
}

impl FocusReport {
    pub fn passed(&self) -> bool {
        vfy::vfy_passed(self.violations.len() as u64).unwrap()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteCoverReport {
    pub scope: &'static str,
    pub violations: Vec<String>,
}

impl RouteCoverReport {
    pub fn passed(&self) -> bool {
        vfy::vfy_passed(self.violations.len() as u64).unwrap()
    }
}

/// Static app-authoring quiet-scroll advisory (`LLP 1172.005` E2, `LLP 1196` D5b).
/// Distinct from `engine/cost` M2 implementation cost laws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuietScrollAdvisory {
    pub tag: String,
    pub test_id: Option<String>,
    pub has_scroll_reader: bool,
    pub advisory: String,
}

fn id(node: Option<u32>) -> u64 {
    node.map_or(1 << 32, u64::from)
}

fn descendant(snapshot: &Snapshot, mut child: Option<u32>, target: Option<u32>) -> bool {
    for distance in 0.. {
        match vfy::vfy_ancestor(id(child), id(target), distance).unwrap() {
            0 => return false,
            1 => return true,
            2 => child = snapshot.parent(child.unwrap()),
            _ => panic!("bad parent request"),
        }
    }
    unreachable!()
}

pub fn check_pointer_reachability(snapshot: &Snapshot, offset: Offset) -> ReachabilityReport {
    let mut job = [0; 9];
    let mut occluded = Vec::new();
    for node in snapshot.paint_order() {
        let item = snapshot.item(node);
        let bounds = snapshot.window_frame(node);
        let (x, y, w, h) = bounds.unwrap_or_default();
        let flags = item.map_or(0, |i| i.node.flags);
        let mut op = vfy::vfy_pointer(
            &mut job,
            0,
            flags,
            item.is_some(),
            snapshot.takes_input(node),
            snapshot.inert(node),
            snapshot.navigation_covered(node),
            bounds.is_some(),
            x,
            y,
            w,
            h,
            id(None),
            false,
        )
        .unwrap();
        loop {
            match op {
                1 => {
                    let hit = snapshot.hit(
                        f32::from_bits(job[2] as u32),
                        f32::from_bits(job[3] as u32),
                        offset,
                    );
                    let reached = descendant(snapshot, hit, Some(node));
                    op = vfy::vfy_pointer(
                        &mut job,
                        1,
                        flags,
                        true,
                        true,
                        false,
                        false,
                        true,
                        x,
                        y,
                        w,
                        h,
                        id(hit),
                        reached,
                    )
                    .unwrap();
                }
                2 => {
                    let hits_observed = job[4..].iter().map(|&v| u32::try_from(v).ok()).collect();
                    occluded.push(OccludedControl {
                        node,
                        bounds: (x, y, w, h),
                        hits_observed,
                    });
                    break;
                }
                3 => break,
                _ => panic!("bad sample request"),
            }
        }
    }
    ReachabilityReport {
        scope: HOSTLESS_SCENE_SCOPE,
        checked_controls: job[0] as usize,
        occluded,
    }
}

fn message(kind: u32, node: u64, modal: u64, url: &str, top: &str) -> String {
    let mut text = vec![0; 160 + url.len() + top.len()];
    let n = vfy::vfy_message(kind, node, modal, url.as_bytes(), top.as_bytes(), &mut text).unwrap();
    assert!(n > 0 && n <= text.len() as u64);
    text.truncate(n as usize);
    String::from_utf8(text).unwrap()
}

pub fn check_modal_focus_and_back(
    snapshot: &Snapshot,
    active: Option<u32>,
    restored: Option<u32>,
) -> FocusReport {
    let mut top = id(None);
    for node in snapshot.paint_order() {
        let role = snapshot.role(node);
        top = vfy::vfy_modal(
            top,
            node,
            role == Some(Role::Dialog),
            role == Some(Role::Alertdialog),
            snapshot.inert(node),
        )
        .unwrap();
    }
    let bits = vfy::vfy_focus(
        top,
        id(active),
        id(restored),
        descendant(snapshot, active, u32::try_from(top).ok()),
        active.is_some_and(|n| snapshot.inert(n)),
        restored.is_some_and(|n| snapshot.item(n).is_some()),
        restored.is_some_and(|n| snapshot.inert(n)),
    )
    .unwrap();
    let mut violations = Vec::new();
    for (reason, node) in [(1, active), (2, active), (4, restored), (8, restored)] {
        if bits & reason != 0 {
            violations.push(message(reason, id(node), top, "", ""));
        }
    }
    FocusReport {
        scope: HOSTLESS_SCENE_SCOPE,
        violations,
    }
}

pub fn check_covered_routes(snapshot: &Snapshot, opaque: &BTreeSet<String>) -> RouteCoverReport {
    let mut violations = Vec::new();
    let entries = snapshot.entries();
    if let Some((_, top)) = entries.last() {
        for url in opaque {
            let count = vfy::vfy_cover(
                entries.len().try_into().unwrap(),
                top.as_bytes(),
                url.as_bytes(),
            )
            .unwrap();
            for (entry, lower) in &entries[..count as usize] {
                let n = entry.node;
                if vfy::vfy_interactive(snapshot.navigation_covered(n), snapshot.inert(n)).unwrap()
                {
                    violations.push(message(16, n.into(), 0, lower, top));
                }
            }
        }
    }
    RouteCoverReport {
        scope: HOSTLESS_SCENE_SCOPE,
        violations,
    }
}

pub fn check_quiet_scroll_advisory(_file: &File, expanded: &Expanded) -> Vec<QuietScrollAdvisory> {
    let mut result = Vec::new();
    for node in Node::walk(&expanded.root.view) {
        if let Node::Element { tag, attrs, .. } = node {
            let mut state = vfy::vfy_scroll(0, true, tag.as_bytes(), false, &[]).unwrap();
            let mut test_id = None;
            for attr in attrs {
                let literal = match &attr.value {
                    contract_syntax::Expr::Str(s, _) => Some(s),
                    _ => None,
                };
                let value = literal.map_or(&[][..], |s| s.as_bytes());
                let next =
                    vfy::vfy_scroll(state, false, attr.name.as_bytes(), literal.is_some(), value)
                        .unwrap();
                if (next ^ state) & 4 != 0 {
                    test_id = literal.cloned();
                }
                state = next;
            }
            if state & 1 != 0 {
                let has_scroll_reader = state & 2 != 0;
                result.push(QuietScrollAdvisory {
                    tag: tag.clone(),
                    test_id,
                    has_scroll_reader,
                    advisory: message(if has_scroll_reader { 64 } else { 32 }, 0, 0, "", ""),
                });
            }
        }
    }
    result
}
