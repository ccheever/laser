use super::*;

#[test]
fn harvest_web_bindings() {
    let limit = u32::MAX as usize;
    for (n, next) in [(0,Some(1)),(256,Some(512)),(limit/2,Some(limit-1)),
                      (limit/2+1,Some(limit)),(limit, None),(usize::MAX,None)] {
        assert_eq!(crate::web_k::next_capacity(n),next);
    }
    let mut rows = Vec::new();
    let mut record = |op: u32, flags: u32, source: &str, result: Result<String, String>| {
        rows.push(serde_json::json!([op, flags, source, result]));
    };
    let mut seed = 0x1749u32;
    for cold in [false, true] {
        let hook = if cold {
            "restore(saved);turn.error=error;"
        } else {
            "function putBack(saved){"
        };
        for input in ["".into(), hook.into(), hook.repeat(2), format!("🐾{hook}β")] {
            record(0, cold.into(), &input, rollback(&input, cold));
        }
        for _ in 0..12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let input = format!(
                "{seed}{}{}",
                hook.repeat((seed % 3) as usize),
                &hook[..seed as usize % hook.len()]
            );
            record(0, cold.into(), &input, rollback(&input, cold));
        }
    }
    let members = include_str!("binding-members.js");
    for input in [members.into(), String::new(), PRUNED_CHILD.repeat(2)] {
        record(1, 0, &input, viewport_members(&input));
    }
    for flat in [false, true] {
        for narrow in [false, true] {
            let flags = flat as u32 + 2 * narrow as u32;
            record(2, flags, members, membership_reader(members, flat, narrow));
            for anchor in [
                "version()",
                MEMBER_EQUAL,
                "members()",
                "scopeCovered(identity,old,version,members)",
            ] {
                for replacement in [String::new(), anchor.repeat(2)] {
                    let s = members.replace(anchor, &replacement);
                    record(2, flags, &s, membership_reader(&s, flat, narrow));
                }
            }
        }
        record(9, flat.into(), "", Ok(region_store(flat)));
        record(10, flat.into(), "", runtime(flat));
    }
    for (op, table) in [(3, SCOPE_INSTANCE_HOOKS), (4, SCOPE_COMMIT_HOOKS)] {
        let s = table.iter().map(|r| r.0).collect::<Vec<_>>().join(";");
        record(op, 0, &s, hooks(&s, table));
        for (a, _) in table {
            for to in [String::new(), a.repeat(2)] {
                let src = s.replace(a, &to);
                record(op, 0, &src, hooks(&src, table));
            }
        }
    }
    record(5, 0, RUNTIME, scoped_runtime(RUNTIME));
    for marker in [
        "return old.value;",
        "const value=compute();",
        "{inputs,value}",
        "if(!visible)return old?.value||[];",
        "const identity=id+'|'+key,old=bindingCache.get(identity);",
        "const identity=id+'|'+key,old=regionCache.get(identity);",
        "regionCache.set(identity,",
        "const inputs=version();if(old&&",
    ] {
        let mut s = RUNTIME.replacen(marker, "", 1);
        record(5, 0, &s, scoped_runtime(&s));
        s.push_str(marker);
        s.push_str(marker);
        record(5, 0, &s, scoped_runtime(&s));
    }
    let compiled = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    let mut plan = Plan::new(&compiled);
    for flags in 0..16 {
        let instances = flags & 2 != 0;
        plan.facts.binding_graph.set(flags & 8 != 0);
        plan.facts.covered_regions.set(flags & 1 != 0);
        plan.facts.cold_region = (flags & 4 != 0).then(|| crate::plan::ColdRegion {
            prelude: String::new(),
            module_url: false,
            has_url: true,
            slots: Vec::new(),
        });
        for template in [include_str!("mutation.js"), include_str!("region-turn.js")] {
            record(6, flags, template, cache_turn(&plan, template, instances));
            if flags == 1 {
                for anchor in ["/*cache.entry*/", "/*cache.begin*/", "/*cache.accept*/"] {
                    for to in [String::new(), anchor.repeat(2)] {
                        let s = template.replace(anchor, &to);
                        record(6, flags, &s, cache_turn(&plan, &s, instances));
                    }
                }
            }
        }
    }
    for enabled in [false, true] {
        plan.facts.covered_regions.set(enabled);
        record(11, enabled.into(), "", Ok(cache_declarations(&plan).into()));
        for s in [
            RUNTIME,
            "",
            "const bindingCache=new Map(),regionCache=new Map();",
        ] {
            record(7, enabled.into(), s, cache_runtime(&plan, s.into()));
        }
        if enabled {
            crate::expr::Helper::Data.require(&plan);
        }
        let source = crate::resource::RUNTIME;
        for s in [source.to_string(), String::new(), source.repeat(2)] {
            record(
                8,
                enabled.into(),
                &s,
                data_resource_patch(&plan, &s).map(|s| s.into_owned()),
            );
        }
    }
    let rows_js = crate::control_emission::row_runtime();
    for flags in 0..=3 {
        let pins = if flags & 1 != 0 {
            "if(row.pins)pinChildren(node,row);"
        } else {
            ""
        };
        let placement = crate::control_emission::ROW_PLACEMENT;
        let mut cases = vec![rows_js.clone()];
        for anchor in [
            "const old=new Map(Array.from(parent.children,n=>[n.dataset.k,n]));",
            "function patch(parent,rows){",
            "for(const row of rows){let node=",
            "old.delete(row.key);if(!node)",
            "node._press=row.press;",
            "if(row.text!==undefined){if(node.textContent!==String(row.text))node.textContent=String(row.text);}",
        ] {
            for to in [String::new(),anchor.repeat(2)] { cases.push(rows_js.replace(anchor,&to)); }
        }
        for s in cases {
            let answer = dom(&s, flags & 1 != 0, pins, flags & 2 != 0, placement);
            rows.push(serde_json::json!([12, flags, s, answer, pins, placement]));
        }
    }
    let mut plan = Plan::new(&compiled);
    let source = SCOPE_INSTANCE_HOOKS
        .iter()
        .map(|x| x.0)
        .collect::<Vec<_>>()
        .join(";");
    for flags in [0u32, 1, 2, 3, 6, 7, 23, 32, 64, 67, 71, 96] {
        plan.facts.flat_view.set(flags & 1 != 0);
        plan.facts.member_version.set(flags & 4 != 0);
        plan.facts.member_collection.set(flags & 16 != 0);
        plan.facts.development = flags & 32 != 0;
        plan.facts.tx_split = flags & 64 != 0;
        for s in [&source[..], ""] {
            let answer = scope_runtime(&plan, s, flags as usize, flags & 2 != 0);
            rows.push(serde_json::json!([
                13,
                flags,
                s,
                answer,
                plan.nodes.len(),
                flags
            ]));
        }
    }
    for n in [46, 47, 48, 49] {
        let app = format!(
            "component App\n  view\n    column\n{}",
            "      text \"T\"\n".repeat(n)
        );
        let compiled = contract::compile(&app).unwrap();
        let plan = Plan::new(&compiled);
        let answer = scope_runtime(&plan, &source, 1234567890, false);
        rows.push(serde_json::json!([
            13,
            0,
            source,
            answer,
            plan.nodes.len(),
            1234567890
        ]));
    }
    std::fs::write(
        std::env::var_os("WEB_QUERIES").unwrap(),
        serde_json::to_vec(&queries()).unwrap(),
    )
    .unwrap();
    std::fs::write(
        std::env::var_os("WEB_VECTORS").unwrap(),
        serde_json::to_vec(&rows).unwrap(),
    )
    .unwrap();
}

#[path = "../tests/dimensions/writers.rs"]
mod writers;
include!("bindings_queries.rs");
