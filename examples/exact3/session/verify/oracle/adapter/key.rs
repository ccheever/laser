use exact_core_engine::CoreEngine;
use exact_plan::Plan;
use exact_scene as core;
use std::collections::{BTreeMap, BTreeSet};

/// Outstanding HTTP work by ticket: method, URL, target and body.
pub type Work = BTreeMap<u64, (String, String, String, Vec<u8>)>;

/// A control in reading order: its node, its role, and its accessible name.
#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub node: u32,
    pub role: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Observed {
    pub key: u64,
    pub url: String,
    /// The route the scene's entry at the state's URL names, the router's top: its position in
    /// the plan's routes table plus one.
    pub route: Option<u32>,
    pub controls: Vec<Control>,
    /// The controls a press reaches: pressable, enabled and not covered.
    pub presses: Vec<u32>,
    /// The lists and scroll views a scroll reaches: not covered.
    pub scrolls: Vec<u32>,
    /// A refusal leaves the URL, with neither a scene route nor offered controls.
    pub unread: Option<String>,
}

/// The plan selects the reader once for every fork of the walk.
#[derive(Clone, Copy)]
pub enum Schema {
    Core,
    Images,
}

pub enum Snapshot {
    Core(core::Snapshot),
    Images(core::Snapshot, BTreeSet<u32>),
}

#[derive(Default)]
struct Surface {
    route: Option<u32>,
    controls: Vec<Control>,
    presses: Vec<u32>,
    scrolls: Vec<u32>,
    #[cfg(test)]
    reads: Reads,
}

#[cfg(test)]
#[derive(Debug, Default, PartialEq, Eq)]
struct Reads {
    entries: usize,
    nodes: usize,
    image_boxes: usize,
}

fn output(mut capacity: usize, mut fill: impl FnMut(&mut [u8]) -> u64) -> String {
    loop {
        let mut bytes = vec![0; capacity];
        let n = fill(&mut bytes);
        assert!(n <= u32::MAX as u64);
        if n > capacity as u64 {
            capacity = n as usize;
            continue;
        }
        bytes.truncate(n as usize);
        return String::from_utf8(bytes).unwrap();
    }
}
fn line(op: u32, a: u32, b: u32, c: u32, x: &[u8], y: &str, z: &str) -> String {
    output(96 + x.len() + y.len() + z.len(), |out| {
        vfy::vfy_key_text(op, a, b, c, x, y.as_bytes(), z.as_bytes(), out).unwrap()
    })
}
fn reason(op: u32) -> String {
    line(op, 0, 0, 0, &[], "", "")
}
impl Schema {
    pub fn of(plan: &Plan) -> Self {
        let mut nodes = plan.nodes.iter();
        loop {
            let node = nodes.next();
            match vfy::vfy_schema(
                0,
                true,
                node.is_some(),
                false,
                node.map_or(0, |n| u32::from(n.node_type)),
            )
            .unwrap()
            {
                1 => (),
                2 => return Self::Images,
                3 => return Self::Core,
                _ => unreachable!(),
            }
        }
    }
    pub fn read(self, engine: &mut CoreEngine) -> Result<Snapshot, String> {
        let mut op = 1;
        let mut tables = None;
        let mut producer = None;
        let mut revision = None;
        let mut shown = core::Snapshot::default();
        let mut error = None;
        let mut present = true;
        loop {
            op = vfy::vfy_schema(
                op,
                error.is_none(),
                present,
                matches!(self, Self::Images),
                0,
            )
            .unwrap();
            match op {
                4 => match engine.walk() {
                    Ok(t) => {
                        present = t.is_some();
                        tables = t;
                    }
                    Err(e) => error = Some(e),
                },
                5 => match core::Producer::new(1, 1) {
                    Ok(p) => producer = Some(p),
                    Err(e) => error = Some(e),
                },
                6 => match producer.as_mut().unwrap().next(tables.take().unwrap()) {
                    Ok(r) => {
                        present = r.is_some();
                        revision = r;
                    }
                    Err(e) => error = Some(e),
                },
                7 => error = shown.apply(&revision.take().unwrap()).err(),
                8 => return Ok(Snapshot::Core(shown)),
                9 => {
                    return Ok(Snapshot::Images(
                        shown,
                        engine.image_nodes().into_iter().collect(),
                    ))
                }
                10 => return Err(error.unwrap()),
                11 | 12 => return Err(reason(op)),
                _ => unreachable!(),
            }
        }
    }
}
impl Snapshot {
    pub fn visible(&self) -> Vec<u32> {
        let (Self::Core(shown) | Self::Images(shown, _)) = self;
        shown
            .reading_order()
            .into_iter()
            .filter(|&node| vfy::vfy_visible(shown.inert(node)).unwrap())
            .collect()
    }

    fn project<const REVISIT: bool>(
        &self,
        url: &str,
        text: &mut String,
        scrollable: Vec<u32>,
        append_state: impl FnOnce(&mut String),
    ) -> Result<Surface, String> {
        use core::{Authored, Label, Role, Text};
        let (shown, images) = match self {
            Self::Core(s) => (s, None),
            Self::Images(s, i) => (s, Some(i)),
        };
        let mut surface = Surface::default();
        let mut route = 0;
        for (entry, entry_url) in shown.entries() {
            #[cfg(test)]
            {
                surface.reads.entries += 1;
            }
            *text += &line(
                2,
                entry.order,
                entry.presentation,
                entry.route,
                entry_url.as_bytes(),
                "",
                "",
            );
            route =
                vfy::vfy_route(url.as_bytes(), entry_url.as_bytes(), route, entry.route).unwrap();
        }
        surface.route = std::num::NonZeroU32::new(route).map(|r| r.get());
        append_state(text);
        surface.scrolls = scrollable
            .into_iter()
            .filter(|&n| vfy::vfy_visible(shown.inert(n)).unwrap())
            .collect();
        let order = shown.all_reading_order();
        for cursor in 0.. {
            let ordinal =
                vfy::vfy_read_order(order.len().try_into().unwrap(), cursor, REVISIT).unwrap();
            if ordinal == 0 {
                break;
            }
            let node = order[ordinal as usize - 1];
            #[cfg(test)]
            {
                surface.reads.nodes += 1;
            }
            let item = shown.item(node);
            let (mut depth, mut at) = (0, node);
            loop {
                let parent = shown.parent(at);
                match vfy::vfy_depth(item.is_some(), parent.is_some(), depth).unwrap() {
                    0 => break,
                    u64::MAX => return Err(reason(13)),
                    d => {
                        depth = d as u32;
                        at = parent.unwrap();
                    }
                }
            }
            let n = item.unwrap().node;
            let inert = shown.inert(node);
            let role = shown.role(node);
            let bits = vfy::vfy_control(
                n.flags,
                inert,
                shown.takes_input(node),
                images.is_some_and(|m| m.contains(&node)),
                shown
                    .row::<Authored>(node)
                    .and_then(|(r, _)| Role::of(r.role))
                    .is_some(),
                role.is_some(),
            )
            .unwrap();
            let spelling = role.map(|r| format!("{r:?}")).unwrap_or_default();
            let role = line(3, bits, 0, 0, spelling.as_bytes(), "", "");
            let label = shown.row::<Label>(node).map(|(_, s)| s.as_str());
            let shows = shown.row::<Text>(node).map(|(_, s)| s.as_str());
            *text += &line(4, depth, n.kind, n.flags, role.as_bytes(), "", "");
            *text += &line(
                5,
                label.is_some().into(),
                shows.is_some().into(),
                inert.into(),
                &[],
                label.unwrap_or_default(),
                shows.unwrap_or_default(),
            );
            if bits & 4 != 0 {
                #[cfg(test)]
                {
                    surface.reads.image_boxes += 1;
                }
                let xywh = [n.x, n.y, n.width, n.height].map(f32::to_bits);
                *text += &output(96, |out| vfy::vfy_image(&xywh, out).unwrap());
            }
            if bits & 1 != 0 {
                surface.controls.push(Control {
                    node,
                    role,
                    name: shown.name(node).unwrap_or_default(),
                });
            }
            if bits & 2 != 0 {
                surface.presses.push(node);
            }
        }
        Ok(surface)
    }
}
pub(crate) fn digest(bytes: &[u8]) -> u64 {
    vfy::vfy_hash(bytes).unwrap()
}

pub(super) fn state(
    work: bool,
    rows: impl Iterator<Item = (String, String, String, Vec<u8>)>,
    router: &str,
) -> String {
    let mut buf = Vec::new();
    let mut cuts = Vec::new();
    for (a, b, c, d) in rows {
        for data in [a.as_bytes(), b.as_bytes(), c.as_bytes(), &d] {
            cuts.push(buf.len().try_into().unwrap());
            buf.extend_from_slice(data);
        }
        cuts.push(buf.len().try_into().unwrap());
    }
    let mut ids = vec![0; cuts.len() / 5];
    output(buf.len() + ids.len() * 32, |out| {
        vfy::vfy_state(work, &buf, router.as_bytes(), &cuts, &mut ids, out).unwrap()
    })
}
pub fn observe(
    url: String,
    shown: Result<Snapshot, String>,
    writes: impl Iterator<Item = (String, String)>,
    work: Work,
    router: &str,
    scrollable: Vec<u32>,
) -> Result<Observed, String> {
    observe_with_provider(url, shown, writes, work, None, router, scrollable)
}
pub fn observe_with_provider(
    url: String,
    shown: Result<Snapshot, String>,
    writes: impl Iterator<Item = (String, String)>,
    work: Work,
    provider: Option<&[u8]>,
    router: &str,
    scrollable: Vec<u32>,
) -> Result<Observed, String> {
    let mut text = line(1, shown.is_err().into(), 0, 0, url.as_bytes(), "", "");
    let append = |s: &mut String| {
        *s += &state(
            false,
            writes.map(|(k, v)| (k, v, String::new(), vec![])),
            router,
        );
        *s += &state(true, work.into_values(), router);
        if let Some(data) = provider {
            *s += &line(6, 0, 0, 0, data, "", "");
        }
    };
    let (surface, unread) = match shown {
        Ok(snapshot) => (
            snapshot.project::<false>(&url, &mut text, scrollable, append)?,
            None,
        ),
        Err(why) => {
            append(&mut text);
            (
                Surface {
                    scrolls: scrollable,
                    ..Default::default()
                },
                Some(why),
            )
        }
    };
    Ok(Observed {
        key: digest(text.as_bytes()),
        url,
        route: surface.route,
        controls: surface.controls,
        presses: surface.presses,
        scrolls: surface.scrolls,
        unread,
    })
}
#[cfg(test)]
#[path = "key_tests.rs"]
mod tests;
