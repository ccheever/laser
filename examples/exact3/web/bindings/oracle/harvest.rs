use super::*;

#[test]
fn harvest_web_bindings() {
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
    std::fs::write(std::env::var_os("WEB_QUERIES").unwrap(),serde_json::to_vec(&queries()).unwrap()).unwrap();
    std::fs::write(
        std::env::var_os("WEB_VECTORS").unwrap(),
        serde_json::to_vec(&rows).unwrap(),
    )
    .unwrap();
}

#[path="../tests/dimensions/writers.rs"]
mod writers;
include!("bindings_queries.rs");
