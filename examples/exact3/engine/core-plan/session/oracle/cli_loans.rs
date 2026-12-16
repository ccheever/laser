// Feed the original component through the same callback and collections
// as cli/src/ops/check.rs. The CLI's outer loop visits only missing keys.
use exact_core_plan::{AdmissionHost, AdmissionSite};
use std::collections::{BTreeMap, BTreeSet};

fn triple(site: AdmissionSite) -> [u32; 3] {
    use AdmissionSite::*;
    match site {
        Node(id) => [0, id.0, 0],
        Handler(node, id) => [1, node.0, id.0],
        ModuleSource(id) => [2, id.0, 0],
        Send(id) => [3, id.0, 0],
        Binding(id) => [4, id.0, 0],
        NodeBinding(node, id) => [5, node.0, id.0],
        Resource(id) => [6, id.0, 0],
    }
}

fn main() {
    use AdmissionHost::*;
    let src = include_str!("error_image.contract");
    let scroll = include_str!("scroll.contract").replace(r#""scroll""#, r#""visible""#);
    let mut callbacks = 0;
    for (n, source) in [
        src.to_owned(),
        src.replace("image \"", "iframe src=\""),
        scroll,
    ]
    .iter()
    .enumerate()
    {
        let plan = contract::compile(source).unwrap();
        let data = plan.encode();
        let bytes = data
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("plan {n} {bytes}");
        for (i, node) in plan.nodes.iter().enumerate() {
            let outer = node
                .arm
                .and_then(|a| plan.region(plan.arm(a).region).parent);
            println!(
                "node {i} {} {} {}",
                node.node_type as u32,
                node.parent.map_or(u32::MAX, |p| p.0),
                outer.map_or(u32::MAX, |p| p.0)
            );
        }
        for (i, handler) in plan.handlers.iter().enumerate() {
            println!("event {i} {} {}", handler.event as u32, handler.action.0);
        }
        for (h, host) in [Portable, UIKit, AppKit, AndroidCanvas]
            .into_iter()
            .enumerate()
        {
            let mut sites = BTreeMap::<String, BTreeSet<AdmissionSite>>::new();
            let mut calls = Vec::new();
            let answer = exact_core_link::DYNAMIC
                .admit_on(host, &plan, |site, key| {
                    calls.push((site, key.to_owned()));
                    sites.entry(key.to_owned()).or_default().insert(site);
                })
                .unwrap();
            let missing = &answer.missing;
            println!("host {n} {h} {}", missing.len());
            for (i, (key, count)) in missing.iter().enumerate().rev() {
                let set = sites.get(key);
                println!(
                    "row {i} {count} {} {}",
                    set.is_some(),
                    set.map_or(0, BTreeSet::len)
                );
            }
            for (site, key) in calls {
                if let Some(i) = missing.keys().position(|k| k == &key) {
                    let [tag, a, b] = triple(site);
                    println!("add {i} {tag} {a} {b}");
                    callbacks += 1;
                }
            }
            for (i, key) in missing.keys().enumerate() {
                for (j, &site) in sites.get(key).into_iter().flatten().enumerate() {
                    let [tag, a, b] = triple(site);
                    println!("read {i} {j} {tag} {a} {b}");
                }
            }
        }
    }
    assert!(callbacks > 0);
}
