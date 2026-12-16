#![allow(dead_code)]
use exact_plan::{ArmsId, NodesId, Plan};
use index::ChildItem;
use serde_json::json;
use std::{rc::Rc, sync::Arc};
mod index;
include!("rows.rs");

fn children(plan: &Plan) {
    let input = rows(plan);
    let idx = index::PlanIndex::new(Arc::new(plan.clone()));
    let mut ids = Vec::new();
    let mut offsets = vec![0];
    let id = |tag, n| {
        input
            .chunks_exact(6)
            .position(|v| v[0] == tag && v[1] == n)
            .unwrap()
    };
    for bucket in std::iter::once(idx.children(None, None))
        .chain((0..plan.nodes.len()).map(|i| idx.children(Some(NodesId(i as u32)), None)))
        .chain((0..plan.arms.len()).map(|i| idx.children(None, Some(ArmsId(i as u32)))))
    {
        for child in bucket {
            ids.push(match child {
                ChildItem::Node(n) => id(0, n.0),
                ChildItem::Region(n) => id(1, n.0),
                ChildItem::Use(n) => id(2, n.0),
                ChildItem::Slot(n) => id(3, n.0),
            });
        }
        offsets.push(ids.len());
    }
    for i in 0..plan.arms.len() {
        for s in idx
            .slots_by_owner
            .get(&ArmsId(i as u32))
            .into_iter()
            .flatten()
        {
            ids.push(id(4, s.0));
        }
        offsets.push(ids.len());
    }
    let each: Vec<_> = idx
        .each_by_parent
        .iter()
        .map(|v| v.map_or(0, |r| r.0 + 1))
        .collect();
    println!(
        "{}",
        json!([
            "index",
            plan.nodes.len(),
            plan.arms.len(),
            input,
            offsets,
            each,
            ids
        ])
    );
}

include!("extra.rs");
include!("traversal.rs");
include!("events.rs");
include!("scope.rs");
fn main() {
    scope_vectors();
    dispatch_vectors();
    key_vectors();
    viewport_vectors();
    synthetic_codes();
    let src = include_str!("mod.rs");
    let row = src
        .split("fn views_in_one_row_share_a_frame()")
        .nth(1)
        .unwrap()
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let simple = contract::compile(row).unwrap();
    observe::lexical_vectors(&simple);
    observe::resource_vectors(&simple);
    let (blog, _) = contract::compile_path_mapped(std::path::Path::new(
        "../../apps/web-fixture/static-blog/app.contract",
    ))
    .unwrap();
    for (p, url) in [(&simple, "/"), (&blog, "/articles/layout-solvers")] {
        let index = Rc::new(exact_core_engine::PlanIndex::new(Arc::new(p.clone())));
        let view =
            exact_core_engine::project_static_snapshot_indexed(&index, url, None, &[]).unwrap();
        assert!(view.journal().next().is_none());
        assert!(!view.roots().is_empty());
        children(p);
        code_vectors(p);
        traversal(p, url);
    }
    traversal(&blog, "/");
    traversal(&blog, "/articles/absent");
    let words = (0..35)
        .map(|i| format!("\"k{i}\""))
        .collect::<Vec<_>>()
        .join(",");
    let many = row.replace("[\"a\", \"b\"]", &format!("[{words}]"));
    let mut list = contract::compile(&many).unwrap();
    list.nodes.to_mut()[0].node_type = exact_kernel_style::NodeType::List as u8;
    traversal(&list, "/");
    let mut seed = 73u32;
    for _ in 0..5 {
        let mut p = blog.clone();
        for n in p.nodes.to_mut() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            n.order = seed % 4;
            n.parent = (seed & 256 != 0).then_some(NodesId(0));
        }
        children(&p);
    }
    audit_vectors();
}

fn audit_vectors() {
    for n in [16, 17, 18, 40] {
        let mut b = PlanBuilder::new(0, 0);
        for i in 0..n {
            let order = if n == 18 { (n - i) / 3 } else { i % 2 };
            b.node(0, None, None, order, &[], &[], None);
        }
        children(b.plan());
    }
    let idx = index::PlanIndex::new(Arc::new(PlanBuilder::new(0, 0).plan().clone()));
    for (i, (ids, key)) in [
        (vec![5, 7], 7),
        (vec![3], 3),
        (vec![5, 7, 9], 9),
        (vec![9, 9], 9),
        (vec![1, 5, 9], 9),
        (vec![5, 7, 9], 13),
    ]
    .into_iter()
    .enumerate()
    {
        lookup_vector(&idx, i as u32, ids, key);
    }
    // Empty key between Field and Eq. The predicate ends in Return.
    let mut p = PlanBuilder::new(0, 0).plan().clone();
    let raw = vec![
        7, 0, 0, 0, 0, 49, 18, 0, 0, 0, 38, 0, 0, 12, 0, 0, 21, 40, 33, 24, 40,
    ];
    p.code = raw.clone().into();
    let slice = Code {
        offset: 0,
        len: raw.len() as u32,
    };
    assert!(index::detect_for_oracle(&p, slice, &[true]).is_none());
    println!("{}", json!(["find", raw, [1], [], []]));
    for pc in [9, 10, 11, 99, 100, 101, 999, 1000, 1001] {
        let mut bytes = vec![4; pc];
        bytes.push(255);
        uncached_vector(bytes);
    }
}
