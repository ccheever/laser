// Growth of the inputs audits found superlinear: a linear chain of views
// for head_of, a navigation root with N routes for head_of, inactive_of
// and tab_panels, a decorations record with N spans, and N faces of a
// wide colour, each a handle request, for atom_face_paint. Each size is
// timed five times and the fastest run kept, for both APIs, and both
// answers are compared at every size.
use crate::{bridge, decorations, head};
use exact_kernel_style::{NodeType, PropId, PropList, PropValue};
use exact_plan_kernel_helpers as stock;
use std::time::Instant;

fn best(mut f: impl FnMut()) -> u128 {
    (0..5)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_nanos()
        })
        .min()
        .unwrap()
}

// One tree, readable by both crates' node callbacks.
struct Tree {
    ty: Vec<NodeType>,
    props: Vec<PropList>,
    kids: Vec<Vec<u32>>,
    parent: Vec<Option<u32>>,
}

impl Tree {
    fn new(rows: Vec<(NodeType, Vec<(PropId, String)>, Vec<u32>)>) -> Tree {
        let mut parent = vec![None; rows.len()];
        for (i, row) in rows.iter().enumerate() {
            for &k in &row.2 {
                parent[k as usize] = Some(i as u32);
            }
        }
        let mut t = Tree { ty: vec![], props: vec![], kids: vec![], parent };
        for (ty, text, kids) in rows {
            let mut p = PropList::new();
            for (k, v) in text {
                p.set(k, v.as_str().into());
            }
            t.ty.push(ty);
            t.props.push(p);
            t.kids.push(kids);
        }
        t
    }
    fn parent(&self, i: u32) -> Option<u32> {
        self.parent.get(i as usize).copied().flatten()
    }
}

macro_rules! node {
    ($t:expr, $ids:expr) => {
        |i: u32| {
            let i = i as usize;
            $t.kids.get(i).map(|k| ($t.ty[i], &$t.props[i], ($ids)(k)))
        }
    };
}

// Root 0 has NavigationBack=go, NavigationKey=a and children 1..=n;
// child 1 has NavigationKey=a and children 2..=n NavigationKey=b.
fn wide(n: u32) -> Tree {
    let mut rows = vec![(
        NodeType::View,
        vec![(PropId::NavigationBack, "go".to_string()), (PropId::NavigationKey, "a".to_string())],
        (1..=n).collect(),
    )];
    for i in 1..=n {
        let key = if i == 1 { "a" } else { "b" };
        rows.push((NodeType::View, vec![(PropId::NavigationKey, key.to_string())], vec![]));
    }
    Tree::new(rows)
}

// n plain views, then a tab list with one tab and its panel.
fn tabs(n: u32) -> Tree {
    let mut rows: Vec<_> = (0..n).map(|_| (NodeType::View, vec![], vec![])).collect();
    rows.push((
        NodeType::View,
        vec![(PropId::AccessibilityRole, "tablist".to_string())],
        vec![n + 1],
    ));
    rows.push((
        NodeType::View,
        vec![
            (PropId::AccessibilityRole, "tab".to_string()),
            (PropId::AccessibilityControls, "p".to_string()),
        ],
        vec![],
    ));
    rows.push((
        NodeType::View,
        vec![(PropId::AccessibilityRole, "tabpanel".to_string()), (PropId::Id, "p".to_string())],
        vec![],
    ));
    Tree::new(rows)
}

fn chain(n: u32) -> Tree {
    let rows = (0..n)
        .map(|i| {
            if i + 1 < n {
                (NodeType::View, vec![], vec![i + 1])
            } else {
                (NodeType::Head, vec![(PropId::HeadTitle, "t".to_string())], vec![])
            }
        })
        .collect();
    Tree::new(rows)
}

pub fn run() {
    let sizes = [1000u32, 2000, 4000, 8000];
    let mut times: Vec<(&str, Vec<u128>)> = [
        "head_of",
        "wide_head_of",
        "wide_inactive_of",
        "wide_tab_panels",
        "decode",
        "wide_paint",
    ]
        .iter()
        .map(|name| (*name, Vec::new()))
        .collect();
    for &n in &sizes {
        let mut out = |slot: usize, rust: u128, k: u128| {
            println!("scale {} n={n} rust_ns={rust} k_ns={k}", times[slot].0);
            times[slot].1.push(k);
        };
        for (slot, t) in [(0, chain(n)), (1, wide(n))] {
            let a = stock::head::head_of(vec![0], node!(t, stock::head::Children::ids));
            let b = head::head_of(vec![0], node!(t, head::Children::ids));
            assert_eq!(format!("{a:?}"), format!("{b:?}"));
            let rust = best(|| {
                stock::head::head_of(vec![0], node!(t, stock::head::Children::ids));
            });
            let k = best(|| {
                head::head_of(vec![0], node!(t, head::Children::ids));
            });
            out(slot, rust, k);
        }
        let t = wide(n);
        let a = stock::head::inactive_of(n, node!(t, stock::head::Children::ids), |i| t.parent(i), |_| None);
        let b = head::inactive_of(n, node!(t, head::Children::ids), |i| t.parent(i), |_| None);
        assert!(a && b);
        let rust = best(|| {
            stock::head::inactive_of(n, node!(t, stock::head::Children::ids), |i| t.parent(i), |_| None);
        });
        let k = best(|| {
            head::inactive_of(n, node!(t, head::Children::ids), |i| t.parent(i), |_| None);
        });
        out(2, rust, k);
        let t = tabs(n);
        let roots: Vec<u32> = (0..n).chain([n, n + 2]).collect();
        let a = stock::head::tab_panels(&node!(t, stock::head::Children::ids), &stock::head::Children::ids(&roots));
        let b = head::tab_panels(&node!(t, head::Children::ids), &head::Children::ids(&roots));
        assert_eq!(a, vec![n + 2]);
        assert_eq!(a, b);
        let rust = best(|| {
            stock::head::tab_panels(&node!(t, stock::head::Children::ids), &stock::head::Children::ids(&roots));
        });
        let k = best(|| {
            head::tab_panels(&node!(t, head::Children::ids), &head::Children::ids(&roots));
        });
        out(3, rust, k);
        let spans: Vec<String> = (0..n)
            .map(|i| format!(r#"{{"name":"s{i}","start":{i},"end":{}}}"#, i + 1))
            .collect();
        let text = format!(r#"{{"value":"x","spans":[{}]}}"#, spans.join(","));
        assert_eq!(
            format!("{:?}", stock::decorations::decode(&text)),
            format!("{:?}", decorations::decode(&text))
        );
        let rust = best(|| {
            stock::decorations::decode(&text).unwrap();
        });
        let k = best(|| {
            decorations::decode(&text).unwrap();
        });
        out(4, rust, k);
        let mut b = exact_plan::builder::PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        b.node(0, None, None, 0, &[], &[], None);
        let plan = b.finish().unwrap();
        let faces = vec![r#"{"color":"color(display-p3 1 0 0)"}"#; n as usize].join(",");
        let faces = format!("[{faces}]");
        let paint = |f: fn(&exact_plan::Plan, PropId, PropValue, &mut Vec<String>) -> PropValue| {
            let mut bad = vec![];
            (f(&plan, PropId::AtomFaces, PropValue::Str(faces.as_str().into()), &mut bad), bad)
        };
        assert_eq!(paint(stock::bridge::atom_face_paint), paint(bridge::atom_face_paint));
        let rust = best(|| {
            paint(stock::bridge::atom_face_paint);
        });
        let k = best(|| {
            paint(bridge::atom_face_paint);
        });
        out(5, rust, k);
    }
    // Linear work doubles per doubling of n, quadratic quadruples; eight
    // times the input allows a generous 16x (quadratic would be 64x).
    for (name, times) in &times {
        let growth = times[3] as f64 / times[0].max(1) as f64;
        println!("scale {name} growth_8x={growth:.2}");
        assert!(growth < 16.0, "{name} grows {growth:.2}x for 8x the input");
    }
}
