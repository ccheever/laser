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
}
