use super::*;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};
#[derive(Clone, Copy)]
enum PropId {
    HeadTitle,
    HeadDescription,
    HeadStatus,
    Other,
    Href,
}
mod census {
    pub struct Census {
        pub fragment: Option<()>,
    }
}
struct Length(usize);
impl Length {
    fn len(&self) -> usize {
        self.0
    }
}
mod exact_kernel_style {
    pub enum NodeType {
        Head = 1,
    }
}
mod exact_plan {
    #[derive(Copy, Clone)]
    pub struct NodesId(pub u32);
}
struct Region {
    subject: bool,
    key: bool,
    arm: Option<usize>,
}
struct Arm {
    region: usize,
}
struct Binding {
    expr: bool,
}
struct Node {
    node_type: u8,
    bindings: Vec<bool>,
    parent: Option<exact_plan::NodesId>,
    arm: Option<usize>,
}
#[derive(Default)]
struct Plan {
    nodes: Vec<Node>,
    regions: Vec<Region>,
    resources: Vec<()>,
    mutations: Vec<()>,
    excluded: Vec<String>,
    links: Vec<Props>,
    trace: RefCell<Vec<(i32, u32, u32)>>,
}
struct Diagnostic {
    message: String,
}
impl Plan {
    fn binding(&self, b: &bool) -> Binding {
        Binding { expr: *b }
    }
    fn node(&self, i: exact_plan::NodesId) -> &Node {
        &self.nodes[i.0 as usize]
    }
    fn arm(&self, i: usize) -> Arm {
        Arm { region: i }
    }
    fn region(&self, i: usize) -> &Region {
        &self.regions[i]
    }
    fn boot(&self, url: &str) -> Result<Runner<'_>, Diagnostic> {
        let i = url[1..].parse().unwrap();
        self.trace.borrow_mut().push((1, i, 0));
        Ok(Runner(self))
    }
}
struct Runner<'a>(&'a Plan);
struct Props(String);
impl Props {
    fn str(&self, _: PropId) -> Option<&str> {
        Some(&self.0)
    }
}
struct View<'a> {
    props: &'a Props,
}
struct Child {
    id: usize,
}
impl View<'_> {
    fn child_nodes(&self) -> std::iter::Empty<Child> {
        std::iter::empty()
    }
}
impl Runner<'_> {
    fn roots(&self) -> Vec<usize> {
        (0..self.0.links.len()).rev().collect()
    }
    fn inactive(&self, _: usize) -> bool {
        false
    }
    fn view_node(&self, i: usize) -> Option<View<'_>> {
        Some(View {
            props: &self.0.links[i],
        })
    }
}
mod routes {
    pub(super) fn href(p: &super::Plan, url: &str) -> Result<String, String> {
        let mut t = p.trace.borrow_mut();
        let doc = t.last().unwrap().1;
        t.push((2, doc, url[1..].parse().unwrap()));
        Ok(url.into())
    }
}
mod static_pages {
    pub(super) fn enumerated_urls(p: &super::Plan) -> Result<Vec<String>, ()> {
        Ok(p.excluded.clone())
    }
}
mod url_inputs {
    pub(super) fn reads(_: &super::Plan, x: bool, _: bool) -> Option<()> {
        x.then_some(())
    }
}
include!(env!("HEAD_SOURCE"));
fn plan(on: bool) -> Plan {
    Plan {
        nodes: vec![Node {
            node_type: on as u8,
            bindings: vec![],
            parent: None,
            arm: None,
        }],
        ..Plan::default()
    }
}
pub(super) fn exercise(counts: &mut Counts) {
    for id in [
        PropId::HeadTitle,
        PropId::HeadDescription,
        PropId::HeadStatus,
        PropId::Other,
    ] {
        let code = match field(id) {
            Some("title") => 1,
            Some("description") => 2,
            Some("status") => 3,
            None => 0,
            _ => unreachable!(),
        };
        check!(counts, web_pages_field(id as u32, 0, 1, 2), code);
    }
    let mut dst = [0; 512];
    for i in [0, 1, 2, 9, 10, 999, u32::MAX as u64, u64::MAX] {
        let s = filename(Length(i as usize));
        check!(counts, web_pages_file(i, &mut dst), s.len() as i64);
        assert_eq!(&dst[..s.len()], s.as_bytes());
        check!(counts, web_pages_file(i, &mut dst[..s.len() - 1]), -1);
    }
    for count in [1, 2, 3, 11, u32::MAX] {
        for first in ["", "/a", "/文?x"] {
            for fix in [false, true] {
                let s = remedy(first, "home", Length(count as usize), fix);
                check!(
                    counts,
                    web_pages_removed(first.as_bytes(), b"home", count, fix, &mut dst),
                    s.len() as i64
                );
                assert_eq!(&dst[..s.len()], s.as_bytes());
                check!(
                    counts,
                    web_pages_removed(
                        first.as_bytes(),
                        b"home",
                        count,
                        fix,
                        &mut dst[..s.len() - 1]
                    ),
                    -1
                );
            }
        }
    }
    for mask in 0..1024 {
        let [a, b, c, d, e, f, ..] = bits(mask);
        let mut p = plan(a);
        let flags = bits(mask)[..8].iter().map(|&x| x as u8).collect::<Vec<_>>();
        let mut shells = BTreeSet::new();
        let docs = flags
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                let url = format!("/{i}");
                let mut file = i.to_string();
                if x != 0 {
                    match i % 3 {
                        0 => file = "404.html".into(),
                        1 => {
                            shells.insert(file.clone());
                        }
                        _ => p.excluded.push(url.clone()),
                    }
                }
                (url, file)
            })
            .collect::<Vec<_>>();
        check!(
            counts,
            web_pages_known(&flags),
            KnownUrls::with_limit(&p, &docs, &shells, 20).concrete as u32
        );
        check!(
            counts,
            web_pages_patch_end(a, b),
            !patch_end(
                &p,
                &census::Census {
                    fragment: b.then_some(())
                }
            )
            .is_empty()
        );
        let mut files = BTreeMap::new();
        let mut row = serde_json::json!({"document":"doc"});
        if b {
            row["redirect"] = true.into()
        }
        if a {
            files.insert("routes.json".into(), serde_json::to_vec(&[row]).unwrap());
        }
        apply_statuses(
            &mut files,
            if c {
                BTreeMap::from([("doc".into(), 201)])
            } else {
                BTreeMap::new()
            },
        )
        .unwrap();
        let result = files.get("routes.json").map_or(-2, |v| {
            serde_json::from_slice::<serde_json::Value>(v).unwrap()[0]["status"]
                .as_i64()
                .unwrap_or(-1) as i32
        });
        check!(counts, web_pages_statuses(a, b, c, 201), result);
        p.nodes[0].node_type = 0;
        p.nodes[0].arm = Some(0);
        p.nodes.push(Node {
            node_type: c as u8,
            bindings: vec![d],
            arm: Some(1),
            parent: Some(exact_plan::NodesId(0)),
        });
        p.regions = vec![
            Region {
                subject: e,
                key: false,
                arm: None,
            },
            Region {
                subject: false,
                key: f,
                arm: None,
            },
        ];
        p.resources = vec![(); a as usize];
        p.mutations = vec![(); b as usize];
        let nodes = [0, 1, 0, 1, 2, c as u32 + 2 * d as u32];
        let arms = [0, e as u32, 1, f as u32];
        check!(
            counts,
            web_pages_query_free(a, b, &nodes, &arms),
            i32::from(query_independent(&p))
        );
    }
    for limit in [0u64, 1, 512, 4096] {
        for count in [0, limit, limit + 1] {
            for on in [false, true] {
                let mut table = b" [ ] ".to_vec();
                let mut k = KnownUrls {
                    seen: BTreeSet::new(),
                    concrete: count as usize,
                    limit: limit as usize,
                };
                let r = cold_documents(&plan(on), &mut vec![], &mut table, &mut k);
                check!(
                    counts,
                    web_pages_populate(on, count, limit),
                    if r.is_err() {
                        -1
                    } else {
                        i32::from(table == b"[]")
                    }
                );
            }
        }
    }
    for docs in 0..5 {
        for targets in 0..4 {
            let mut p = plan(true);
            p.links = (0..targets).map(|i| Props(format!("/{i}"))).collect();
            let mut documents = (0..docs)
                .map(|i| (format!("/{i}"), i.to_string()))
                .collect();
            let mut known = KnownUrls {
                seen: (0..targets).map(|i| format!("/{i}")).collect(),
                concrete: 0,
                limit: 10,
            };
            cold_documents(&p, &mut documents, &mut b"[]".to_vec(), &mut known).unwrap();
            let mut state = [0; 5];
            for (op, doc, id) in p.trace.into_inner() {
                let serial = state[4];
                check!(
                    counts,
                    web_pages_frontier(
                        &mut state,
                        serial,
                        docs,
                        if serial == 0 { 0 } else { targets },
                        false
                    ),
                    op
                );
                assert_eq!(state[1], doc);
                if op == 2 {
                    assert_eq!(state[2], id);
                }
            }
            let serial = state[4];
            check!(
                counts,
                web_pages_frontier(
                    &mut state,
                    serial,
                    docs,
                    if serial == 0 { 0 } else { targets },
                    false
                ),
                0
            );
            assert_eq!(state[1], docs);
        }
    }
    for (mut state, docs, targets) in [([1, 1, 0, 0, 1], 1, 1), ([2, 0, 1, 1, 2], 1, 1)] {
        let old = state;
        check!(
            counts,
            web_pages_frontier(&mut state, old[4], docs, targets, false),
            -3
        );
        assert_eq!(old, state);
    }
}
