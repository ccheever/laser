#![allow(dead_code, unused_imports)]
extern crate self as snapshot_abi;
include!("bindings.rs");
mod adapted;

use exact_plan::{Code, Plan};
use std::{path::Path, rc::Rc, sync::Arc};

fn fault(kind: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(kind)
}

fn check(plan: Plan, urls: &[&str]) -> usize {
    let index = Rc::new(adapted::PlanIndex::new(Arc::new(plan.clone())));
    let stock = Rc::new(exact_core_engine::PlanIndex::new(Arc::new(plan.clone())));
    let mut cases = 0;
    for url in urls {
        let a = exact_core_engine::project_static_snapshot_indexed(&stock, url, None, &[]).unwrap();
        let b = adapted::project_static_snapshot_indexed(&index, url, None, &[]).unwrap();
        macro_rules! compare {
            ($call:ident($($arg:expr),*)) => {{
                assert_eq!(b.$call($($arg),*), a.$call($($arg),*),
                    "stock mismatch at {} {}", url, stringify!($call));
                cases += 1;
            }}
        }
        compare!(roots());
        compare!(find_views_by_test_id("a"));
        compare!(find_views_by_test_id("b"));
        assert_eq!(
            b.journal().collect::<Vec<_>>(),
            a.journal().collect::<Vec<_>>(),
            "stock mismatch at {url} journal"
        );
        cases += 1;
        let sites = a.view_sites_all();
        assert_eq!(
            b.view_sites_all().len(),
            sites.len(),
            "stock mismatch at {url} sites"
        );
        cases += 1;
        for d in &plan.derives {
            compare!(derive(plan.str(d.name)));
            compare!(eval_root(d.body));
            let expected = a.eval_root_tracking(d.body).map(|v| (v.value, v.reads));
            let got = b.eval_root_tracking(d.body).map(|v| (v.value, v.reads));
            assert_eq!(got, expected, "stock mismatch at {url} tracked");
            cases += 1;
        }
        for (view, node, _) in sites {
            compare!(view_site(view));
            for id in plan.node(node).bindings.iter() {
                let code = plan.binding(id).expr;
                compare!(eval_at_view(view, code));
                compare!(eval_at(view, &plan, code));
            }
            for d in &plan.derives {
                compare!(eval_at_view(view, d.body));
                compare!(eval_at(view, &plan, d.body));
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
    let n = check(simple, &["/"])
        + check(
            blog,
            &[
                "/articles/layout-solvers",
                "/",
                "/articles/absent",
                "/articles/layout-solvers",
            ],
        );
    println!("{n}");
}
