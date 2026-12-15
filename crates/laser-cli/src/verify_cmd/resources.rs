//! @ref LLP 0044.000#source-evidence — answer from one valid graph.
//! The revision describes its sources, independent of the selected target.
use super::{Target, load_target_graph};
use crate::{effects, jstr, std_dir_arg};
use laser_ir::{IrModule, Severity};
use laser_verify::{audit_spec_vacuity, verify_module};

fn valid(m: &mut IrModule) -> bool {
    if m.has_errors() {
        return false;
    }
    verify_module(m);
    !m.has_errors()
        && !audit_spec_vacuity(m)
            .iter()
            .any(|d| d.severity == Severity::Error)
}

pub(super) fn query(args: &[String], target: Target, json: bool) -> i32 {
    let kind = &args[0];
    let mut pos = Vec::new();
    let mut options = args[1..].iter();
    while let Some(arg) = options.next() {
        match arg.as_str() {
            "--std-dir" | "--target" => {
                if options.next().is_none_or(|a| a.starts_with('-')) {
                    eprintln!("missing value for {arg}");
                    return 2;
                }
            }
            "--json" => {}
            a if a.starts_with("--target=") => {}
            a if a.starts_with('-') => {
                eprintln!("unsupported {kind} option {a}");
                return 2;
            }
            a => pos.push(a),
        }
    }
    let [file, name] = pos.as_slice() else {
        eprintln!("usage: laser query {kind} <file> <name> [--target=...] [--json]");
        return 2;
    };
    let mut graph = match load_target_graph(file, std_dir_arg(args).as_deref(), target) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    if !graph.errors.is_empty() || !valid(&mut graph.entry) || !graph.deps.iter_mut().all(valid) {
        eprintln!("cannot report {kind} for an invalid graph. Run laser check {file}");
        return 1;
    }
    let selector = match target {
        Target::Portable => "portable".to_owned(),
        Target::Wasm32 => "wasm32".to_owned(),
        Target::Native(w) => format!(
            "native{}-{}-{}",
            w.bits(),
            std::env::consts::ARCH,
            std::env::consts::OS
        ),
    };
    let revision = graph.revision();
    let evidence = if json {
        format!(
            r#""stage":"source-ir","target":{},"revision":{}"#,
            jstr(&selector),
            jstr(&revision)
        )
    } else {
        format!("source IR  {selector}  {revision}")
    };
    if kind == "effects" {
        effects::query(&graph, file, name, &evidence, json)
    } else {
        layout(&graph.entry, name, &evidence, json)
    }
}

fn layout(m: &IrModule, target: &str, evidence: &str, json: bool) -> i32 {
    if let Some(r) = m.records.iter().find(|r| r.name == target) {
        if json {
            let fjson: Vec<String> = r
                .fields
                .iter()
                .map(|f| {
                    format!(
                        "{{\"name\":{},\"offset\":{},\"size\":{},\"align\":{}}}",
                        jstr(&f.name),
                        f.offset,
                        f.size,
                        f.align
                    )
                })
                .collect();
            println!(
                "{{{evidence},\"kind\":\"record\",\"name\":{},\"layout\":{},\"ownership\":{},\"size\":{},\"align\":{},\"fields\":[{}]}}",
                jstr(&r.name),
                jstr(&format!("{:?}", r.layout_kind)),
                jstr(&format!("{:?}", r.ownership)),
                r.size,
                r.align,
                fjson.join(",")
            );
        } else {
            println!("{evidence}");
            println!(
                "record {} ({:?}, {:?}): sizeof={} align={}",
                r.name, r.layout_kind, r.ownership, r.size, r.align
            );
            for f in &r.fields {
                println!(
                    "  +{:3} {:16} size={} align={}",
                    f.offset, f.name, f.size, f.align
                );
            }
        }
        return 0;
    }
    if let Some(s) = m.sums.iter().find(|s| s.name == target) {
        if json {
            let vjson: Vec<String> = s
                .variants
                .iter()
                .map(|v| {
                    format!(
                        "{{\"tag\":{},\"name\":{},\"fields\":{}}}",
                        v.tag,
                        jstr(&v.name),
                        v.fields.len()
                    )
                })
                .collect();
            println!(
                "{{{evidence},\"kind\":\"sum\",\"name\":{},\"ownership\":{},\"size\":{},\"align\":{},\"variants\":[{}]}}",
                jstr(&s.name),
                jstr(&format!("{:?}", s.ownership)),
                s.size,
                s.align,
                vjson.join(",")
            );
        } else {
            println!("{evidence}");
            println!(
                "sum {} ({:?}): sizeof={} align={}",
                s.name, s.ownership, s.size, s.align
            );
            for v in &s.variants {
                println!(
                    "  tag={:<3} {:16} ({} field(s))",
                    v.tag,
                    v.name,
                    v.fields.len()
                );
            }
        }
        return 0;
    }
    eprintln!("type `{target}` not found in records or sums");
    1
}
