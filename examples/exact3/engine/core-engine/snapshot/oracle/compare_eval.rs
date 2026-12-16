#![allow(dead_code, unused_imports)]
extern crate self as snapshot_abi;
include!("bindings.rs");
mod adapted;

use exact_plan::{Code, Plan};
use std::{path::Path, rc::Rc, sync::Arc};

thread_local! {
    static NEEDED: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

// Only the scratch bindings call this, immediately after a successful
// foreign call. Computing the right answer without the call fails too.
fn observed(entry: &'static str) {
    NEEDED.with(|watch| {
        if watch.get() == Some(entry) {
            watch.set(None);
        }
    });
}

fn fault(kind: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(kind)
}

fn check(plan: Plan, urls: &[&str]) -> usize {
    let index = Rc::new(adapted::PlanIndex::new(Arc::new(plan.clone())));
    let stock = Rc::new(exact_core_engine::PlanIndex::new(Arc::new(plan.clone())));
    let mut cases = 0;
    for url in urls {
        let a = exact_core_engine::project_static_snapshot_indexed(&stock, url, None, &[]).unwrap();
        let b = adapted::project_static_snapshot_indexed(&index, url, None, &[])
            .unwrap_or_else(|e| panic!("stock mismatch at {url} construction: {e}"));
        macro_rules! compare {
            ($call:ident($($arg:expr),*)) => {{
                assert_eq!(b.$call($($arg),*), a.$call($($arg),*),
                    "stock mismatch at {} {}", url, stringify!($call));
                cases += 1;
            }}
        }
        macro_rules! compare_k {
            ($method:ident, $entry:ident, $want:expr, $actual:expr $(,)?) => {{
                let expected = $want;
                NEEDED.with(|watch| watch.set(Some(stringify!($entry))));
                let got = if fault(concat!("stock-", stringify!($method))) {
                    expected.clone()
                } else {
                    $actual
                };
                assert_eq!(
                    got,
                    expected,
                    "stock mismatch at {} {}",
                    url,
                    stringify!($method)
                );
                assert!(
                    NEEDED.with(|watch| watch.take().is_none()),
                    "K bypass at {}",
                    stringify!($method)
                );
                cases += 1;
            }};
        }
        compare!(roots());
        compare_k!(viewport_dark, dark, a.viewport_dark(), b.viewport_dark());
        compare!(visit_location(u64::MAX));
        compare!(location_beneath(u64::MAX));
        if plan.router.is_some() {
            let routes = exact_core_route::Routes::new(&plan).unwrap();
            let value = routes.launch(url).or_else(|_| routes.launch("/")).unwrap();
            let router = routes.router(&value).unwrap();
            for visit in router.tabs.iter().flat_map(|t| &t.stack) {
                compare_k!(
                    visit_location,
                    ce_dev_style_snapshot_visit_location,
                    a.visit_location(visit.id),
                    b.visit_location(visit.id)
                );
                compare_k!(
                    location_beneath,
                    ce_dev_style_snapshot_location_beneath,
                    a.location_beneath(visit.id),
                    b.location_beneath(visit.id)
                );
            }
        }
        compare!(find_views_by_test_id("a"));
        compare!(find_views_by_test_id("b"));
        compare_k!(
            journal,
            note_count,
            a.journal().collect::<Vec<_>>(),
            b.journal().collect::<Vec<_>>()
        );
        let sites = a.view_sites_all();
        compare_k!(
            view_sites_all,
            view_count,
            sites.len(),
            b.view_sites_all().len()
        );
        for d in &plan.derives {
            compare_k!(
                derive,
                ce_snapshot_named,
                a.derive(plan.str(d.name)),
                b.derive(plan.str(d.name))
            );
            compare_k!(
                eval_root,
                evaluate,
                a.eval_root(d.body),
                b.eval_root(d.body)
            );
            let expected = a.eval_root_tracking(d.body).map(|v| (v.value, v.reads));
            compare_k!(
                eval_root_tracking,
                evaluate,
                expected,
                b.eval_root_tracking(d.body).map(|v| (v.value, v.reads))
            );
        }
        for (view, node, _) in sites {
            compare_k!(view_site, view, a.view_site(view), b.view_site(view));
            compare_k!(
                view_tuple_at,
                view,
                a.view_tuple_at(view),
                b.view_tuple_at(view)
            );
            compare_k!(map_back, reverse, a.map_back(view), b.map_back(view));
            compare_k!(site_of, resolve, a.site_of(view), b.site_of(view));
            let expected = a.collection(view).map(|list| {
                (
                    list.count,
                    list.rows
                        .iter()
                        .map(|r| (r.index, r.root))
                        .collect::<Vec<_>>(),
                )
            });
            compare_k!(
                collection,
                view,
                expected,
                b.collection(view).map(|list| {
                    (
                        list.count,
                        list.rows
                            .iter()
                            .map(|r| (r.index, r.root))
                            .collect::<Vec<_>>(),
                    )
                })
            );
            for id in plan.node(node).bindings.iter() {
                let code = plan.binding(id).expr;
                compare_k!(
                    eval_at_view,
                    evaluate,
                    a.eval_at_view(view, code),
                    b.eval_at_view(view, code)
                );
                compare_k!(
                    eval_at,
                    evaluate,
                    a.eval_at(view, &plan, code),
                    b.eval_at(view, &plan, code)
                );
            }
            for d in &plan.derives {
                compare_k!(
                    eval_at_view,
                    evaluate,
                    a.eval_at_view(view, d.body),
                    b.eval_at_view(view, d.body)
                );
                compare_k!(
                    eval_at,
                    evaluate,
                    a.eval_at(view, &plan, d.body),
                    b.eval_at(view, &plan, d.body)
                );
            }
        }
        let mut foreign = plan.clone();
        foreign.code = vec![255].into();
        compare!(eval_at(1, &foreign, Code { offset: 0, len: 1 }));
        compare!(eval_at(u32::MAX, &foreign, Code { offset: 0, len: 1 }));
    }
    cases
}

fn main() {
    let max = u32::MAX as usize;
    assert_eq!(adapted::grow_loan(0, 0), 8);
    assert_eq!(adapted::grow_loan(max / 2, 0), max - 1);
    assert_eq!(adapted::grow_loan(max / 2 + 1, 0), max);
    assert_eq!(adapted::grow_loan(max - 1, 9), max);
    assert_eq!(adapted::loan_capacity(usize::MAX, 2), max);
    let row = include_str!("stock_mod.rs")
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
    let (blog, _) =
        contract::compile_path_mapped(Path::new("../../apps/web-fixture/static-blog/app.contract"))
            .unwrap();
    let words = (0..35)
        .map(|i| format!(r#""k{i}""#))
        .collect::<Vec<_>>()
        .join(",");
    let many = row.replace(r#"["a", "b"]"#, &format!("[{words}]"));
    let mut list = contract::compile(&many).unwrap();
    list.nodes.to_mut()[0].node_type = exact_kernel_style::NodeType::List as u8;
    let n = check(simple, &["/"])
        + check(list, &["/"])
        + check(
            blog,
            &[
                "/articles/layout-solvers",
                "/",
                "/articles/absent",
                "/articles/state-machines",
                "/articles/layout-solvers",
            ],
        );
    println!("{n}");
}
