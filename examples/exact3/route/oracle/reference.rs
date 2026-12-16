include!("projection.rs");
include!("navigation.rs");
use exact_route::*;
use serde_json::{json, Value as V};
use std::io::{self, BufRead};
fn reference(q: &V) -> V {
    let a = q["arg"].as_str().unwrap_or("");
    let key = q["name"].as_str().unwrap_or("");
    if q["table"].is_object() {
        let t: Table = serde_json::from_value(q["table"].clone()).unwrap();
        let op = q["op"].as_str().unwrap();
        let indexed = q["indexed"] == true;
        return match op {
            "name_refs" => json!(t
                .param_names()
                .iter()
                .map(|name| {
                    let ptr = name.as_ptr() as usize;
                    let (i, offset) = t
                        .routes
                        .iter()
                        .enumerate()
                        .find_map(|(i, r)| {
                            let p = ptr.checked_sub(r.pattern.as_ptr() as usize)?;
                            (p + name.len() <= r.pattern.len()).then_some((i, p))
                        })
                        .unwrap();
                    (i, offset, offset + name.len())
                })
                .collect::<Vec<_>>()),
            "tab_refs" => json!(t
                .tab_names()
                .iter()
                .map(|name| t
                    .routes
                    .iter()
                    .position(|r| std::ptr::eq(r.name.as_str(), *name))
                    .unwrap())
                .collect::<Vec<_>>()),
            "lookup" => json!(t.pattern_index(|| {}).lookup(a, || {})),
            "publish" => {
                if indexed || q["checked"] == true {
                    if let Err(e) = t.check() {
                        return json!(e);
                    }
                }
                json!(t.pattern_index(|| {}).fallback())
            }
            "borrow" => {
                let r = state(q);
                let i = r
                    .tabs
                    .iter()
                    .position(|tab| tab.name == r.tab)
                    .unwrap_or(r.tabs.len());
                let positions: Vec<_> = stack(&r)
                    .iter()
                    .enumerate()
                    .filter_map(|(j, e)| e.params.get(a).filter(|v| !v.is_empty()).map(|_| j))
                    .collect();
                json!([i, depth(&r), positions])
            }
            "project" | "layout" | "rects" => projection(&t, q),
            "run" => run(&t, q),
            "read" => {
                let r = state(q);
                let mut reads = json!({"stack":stack(&r),"top":top(&r),"depth":depth(&r),"params":params(&r,a)});
                if let Some(e) = top(&r) {
                    reads["location"] = json!(e.location());
                }
                reads
            }
            "validate" => json!(validate_restored(&t, &state(q)).err()),
            "names" => json!(t.param_names()),
            "tabs" => json!(t.tab_names()),
            "check" => json!(t.check().err()),
            "path" => {
                let args: Vec<_> = q["arg"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                match t.path(key, &args) {
                    Ok(v) => json!(v),
                    Err(e) => json!(e),
                }
            }
            "match" if indexed => json!(CheckedTable::new(t, true).unwrap().matches(a)),
            "pattern" if indexed => json!(CheckedTable::new(t, true).unwrap().matches_pattern(a)),
            "match" => json!(t.matches(a)),
            "pattern" => json!(t.matches_pattern(a)),
            "named" => json!(CheckedTable::new(t, indexed).unwrap().index_named(a)),
            "chain" => json!(t.chain(a)),
            "indices" => {
                let mut visits = 0;
                let idx = t.pattern_index(|| visits += 1);
                let results: Vec<_> = q["arg"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| idx.lookup(s.as_str().unwrap(), || visits += 1))
                    .collect();
                assert_eq!(
                    results,
                    t.pattern_indices(
                        q["arg"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|v| v.as_str().unwrap()),
                        || {}
                    )
                );
                json!({"indices":results,"fallback":idx.fallback(),"visits":visits})
            }
            _ => panic!("{q}"),
        };
    }
    match q["op"].as_str().unwrap() {
        "scalars" => {
            let g = ViewportGeometry::with_separating_hinge(
                u(&q["width"]),
                q["dual"] == true,
                q["separating"] == true,
                u(&q["x"]),
                u(&q["w"]),
            );
            let s = SplitSpec {
                route: 0,
                width: 0,
                min_width: u(&q["minimum"]),
            };
            json!([
                g.hinge.map_or(0, |h| h.x_px),
                g.width_class() == WidthClass::Regular,
                ViewportGeometry::from_width_class(g.width_class()).width_px,
                s.is_open(g)
            ])
        }
        "entry_location" => json!(serde_json::from_value::<Entry>(q["arg"].clone())
            .unwrap()
            .location()),
        "segment" => match encode_route_segment(a) {
            Ok(v) => json!(v),
            Err(e) => json!(e),
        },
        "slot" => {
            let keys: Vec<_> = q["arg"]
                .as_array()
                .unwrap()
                .iter()
                .step_by(2)
                .map(|v| v.as_str().unwrap())
                .collect();
            json!([keys.partition_point(|v| *v < key), keys.contains(&key)])
        }
        "canonical" => json!(canonical(a)),
        "location" => json!(location_of(a)),
        "fragment" => json!(fragment_of(a)),
        "component" => json!(encode_uri_component(a)),
        "fragment_id" => json!(fragment_id(a)),
        "search" => json!(loc::search_param_url(a, key)),
        "protocol" => json!(protocol_location_of(
            a,
            key,
            q["template"].as_str().unwrap()
        )),
        "insert" => {
            let mut p = Params::new();
            for kv in q["arg"].as_array().unwrap().chunks_exact(2) {
                p.insert(
                    kv[0].as_str().unwrap().into(),
                    kv[1].as_str().unwrap().into(),
                );
            }
            let old = p.insert(key.into(), q["value"].as_str().unwrap().into());
            json!([old, p.iter().flat_map(|(k, v)| [k, v]).collect::<Vec<_>>()])
        }
        "params_map" => json!(serde_json::from_value::<Params>(q["arg"].clone()).unwrap()),
        _ => panic!("{q}"),
    }
}
#[cfg(not(any(route_bench,route_grammar)))]
fn main() {
    for line in io::stdin().lock().lines() {
        let request: V = serde_json::from_str(&line.unwrap()).unwrap();
        println!("{}", reference(&request));
    }
}
