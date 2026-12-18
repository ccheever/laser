//! @ref LLP 0046.044#evidence — a source query never selects code.
use crate::jstr;
use laser_pilot::region::Site;
use laser_sunfish::blake3_hex;
use std::fmt::Write;
use std::io::{BufRead, BufReader};

fn strings(items: &[String]) -> String {
    format!(
        "[{}]",
        items.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(",")
    )
}
fn maybe(s: Option<&str>) -> String {
    s.map_or_else(|| "null".into(), jstr)
}
fn site_json(pc: usize, s: &Site) -> String {
    let memory = s.memory.as_ref().map_or_else(||"null".into(), |m| {
        let tuple=m.tuple.as_ref().map_or_else(String::new, |t|
            format!(r#","tuple":{{"first":{},"count":{},"fields":{},"lane_bytes":{},"register_bytes":{}}}"#,
                    t.first,t.count,t.fields,t.lane_bytes,t.register_bytes));
        let update=m.update.map_or_else(||"null".into(),|d|d.to_string());
        let span=m.conditional.as_ref().map_or_else(||"null".into(), |b| {
            format!(r#"{{"status":"conditional","rule":"{}","requires":{},"producer_offsets":{:?},"replays":{}}}"#,
                b.rule,jstr(&b.requires),b.producer_offsets,s.visits)
        });
        format!(r#"{{"view":{},"store":{},"bytes":{},"offset":{},"update":{update},"extent":"{}","span":{span}{tuple}}}"#,
            maybe(m.view.as_deref()),m.store,m.bytes,m.offset,m.extent)
    });
    let guard = s
        .guard
        .map_or_else(|| "null".to_string(), |pc| pc.to_string());
    let loan=s.loan.as_ref().map_or_else(||"null".to_string(),|l|format!(
        r#"{{"status":"conditional","source":{},"target":{},"start":{},"branch":{},"edge":"fallthrough","stride_elements":{},"slot":0,"reload":{},"lane":{},"add":{},"access":{},"element_bytes":{}}}"#,
        jstr(&l.source),jstr(&l.target),l.start,l.exit,l.stride,l.reload,l.lane,l.add,l.access,l.element_bytes));
    let edges = s
        .edges
        .iter()
        .map(|e| {
            let to = e.to.map_or_else(|| "null".into(), |i| (i * 4).to_string());
            format!(
                r#"{{"kind":"{}","to":{to},"missing":{},"nonempty":{},"visits":{}}}"#,
                e.kind,
                strings(&e.missing),
                strings(&e.nonempty),
                e.visits
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let names = if s.required_names.is_empty() {
        String::new()
    } else {
        format!(r#","required_names":{}"#, strings(&s.required_names))
    };
    format!(
        r#"{{"offset":{},"label":{},"line":{},"instruction":{},"expanded":{},"word":"0x{:08x}","reads":{},"writes":{},"zero_extends":{},"flag_origin":{},"guard_offset":{guard},"loan":{loan},"live_in":{}{names},"edges":[{edges}],"memory":{memory},"visits":{}}}"#,
        pc * 4,
        maybe(s.label.as_deref()),
        s.line,
        jstr(&s.text),
        maybe(s.expanded.as_deref()),
        s.word,
        strings(&s.reads),
        strings(&s.writes),
        strings(&s.zero_extends),
        maybe(s.flag_origin.as_deref()),
        strings(&s.inputs),
        s.visits
    )
}
struct Request<'a> {
    table: Option<(&'a str, bool)>,
    source: &'a str,
    reload: usize,
    lane: usize,
    target: &'a str,
    access: usize,
}
fn request<'a>(it: &mut impl Iterator<Item = &'a str>) -> Option<Request<'a>> {
    Some(Request {
        table: None,
        source: it.next()?,
        reload: it.next()?.parse().ok()?,
        lane: it.next()?.parse().ok()?,
        target: it.next()?,
        access: it.next()?.parse().ok()?,
    })
}
enum Values<'a> {
    Listing,
    Body,
    Caller(&'a str),
    Clients(&'a str, &'a str),
    Project(&'a str, &'a str),
}

// @ref LLP 0049.017.009.000#binding-boundary-after-review
// Use the application's ordinary K import graph. A caller name is
// never looked up in a second source tree or an ad hoc concatenation.
fn project_question(file: &str, graph: &str, parent: &str, list: &str) -> Result<String, String> {
    let path = std::path::Path::new(file);
    if !file.ends_with(".lsrk") || !path.is_file() {
        return Err("expected a K application file".into());
    }
    let (p, _) = crate::project::load(path, None, false)?;
    if p.k_sources.is_empty() || p.has_errors() {
        return Err("expected a checked K project for imported clients".into());
    }
    let find = |key: &str| {
        let (module, func) = key.split_once('.').ok_or("expected module.function")?;
        let mut ms = p.modules.iter().filter(|m| m.name == module);
        let m = ms
            .next()
            .ok_or_else(|| format!("missing module {module}"))?;
        if ms.next().is_some() {
            return Err("ambiguous module".to_string());
        }
        let mut fs = m.functions.iter().filter(|f| f.name == func && f.is_pub);
        let f = fs
            .next()
            .ok_or_else(|| format!("missing public function {key}"))?;
        if fs.next().is_some() {
            return Err("ambiguous public function".to_string());
        }
        Ok((m, f))
    };
    let (worker, guard) = find(parent)?;
    // load_k_program uses a single file stem as the root and one flat
    // namespace of sibling K files. Require that unique, loaded source.
    let root = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid K entry")?;
    let clients = list.split(',').collect::<Vec<_>>();
    if !p.k_sources.contains_key(root)
        || clients.last().and_then(|s| s.split_once('.')).map(|x| x.0) != Some(root)
    {
        return Err("last client must belong to the requested application".into());
    }
    use laser_ir::{ScalarTy, Ty};
    if guard.ret_ty != Ty::Scalar(ScalarTy::U32)
        || guard.params.iter().any(|id| {
            !matches!(
                guard.locals[id.0 as usize].ty,
                Ty::Slice {
                    elem: ScalarTy::U32,
                    ..
                }
            )
        })
    {
        return Err(format!(
            "{parent}: imported edit parent needs u32 slices and a u32 result"
        ));
    }
    let (region, _) = crate::region_input::read(worker, graph)?;
    region.project_client_input(&p, &guard.name, &clients)
}

fn inspect(
    file: &str,
    path: &str,
    replay: Option<&str>,
    budgets: (u64, u64),
    json: bool,
    proof: Option<Request<'_>>,
    values: Option<Values<'_>>,
) -> Result<(String, bool), String> {
    if let Some(Values::Project(parent, list)) = values {
        return project_question(file, path, parent, list).map(|q| (q, true));
    }
    let source = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let (beam, _) = laser_syntax::compact::lower_selection(&source)?;
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    if module.has_errors() {
        return Err(module
            .diagnostics
            .iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let (mut region, graph) = crate::region_input::read(&module, path)?;
    if let Some(question) = values {
        let unit = match question {
            Values::Listing => return Ok((graph.trim_end().to_owned(), true)),
            Values::Body => region.value_input()?,
            Values::Caller(name) => region.caller_value_input(name)?,
            Values::Clients(name, list) => region.client_value_input(name, list)?,
            Values::Project(..) => unreachable!(),
        };
        return Ok((unit, true));
    }
    let prepared = if let Some(q) = proof.as_ref() {
        let unit = match q.table {
            Some((table, full)) => region
                .prepare_interval(table, full, q.source, q.reload, q.lane, q.target, q.access)?,
            None => region.loan_proof(q.source, q.reload, q.lane, q.target, q.access)?,
        };
        Some((q.access, unit))
    } else {
        None
    };
    let mut cases = 0;
    let mut oracles = 0;
    if let Some(path) = replay {
        let f = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
        for (i, line) in BufReader::new(f).lines().enumerate() {
            let line = line.map_err(|e| e.to_string())?;
            let line = line.split("//").next().unwrap();
            if line.trim().is_empty() {
                continue;
            }
            oracles += region
                .compare(line, budgets.0, budgets.1)
                .map_err(|e| format!("{path}:{}: {e}", i + 1))? as usize;
            cases += 1;
        }
        if cases == 0 {
            return Err("empty replay file".into());
        }
    }
    if let Some((access, unit)) = prepared {
        let visits = region.report().instructions[access / 4].visits;
        if replay.is_some() && visits == 0 {
            return Err("supplied replay did not exercise the requested access".into());
        }
        return Ok((
            format!(
                "-- replayed calls {cases}, access visits {visits}\n-- source_blake3 {}\n-- region_blake3 {}\n{unit}",
                blake3_hex(source.as_bytes()),
                blake3_hex(graph.as_bytes())
            ),
            true,
        ));
    }
    let name = region.name();
    let report = region.report();
    let clean = report.diagnostics.is_empty();
    let open = [
        "entry domain, adapter and ABI including x30",
        "entry extents, versions and alignment",
        "intended flag producers",
        "fuel and progress",
        "portable equivalence and failure prefixes",
        "independent decode and linked identity",
    ];
    let entry = &report.entry;
    let inputs = report.input_locations;
    let outputs = report.output_locations;
    let status = report.spans;
    let (steps, pilot) = budgets;
    if json {
        let validations=report.validations.iter().map(|v|format!(
            r#"{{"view":{},"start":{},"branch":{},"edge":"fallthrough","stride_elements":{},"predicates":{},"replayed_entries":{}}}"#,
            jstr(&v.view),v.start,v.exit,v.stride,strings(&v.predicates),v.replays
        )).collect::<Vec<_>>().join(",");
        let private = region
            .call_image()
            .zip(region.call_map())
            .map(|(ws,at)| format!(r#","proposed_call_image":{ws:?},"charged_to_direct":{at:?},"call_refinement_proved":false"#))
            .unwrap_or_default();
        let sites = report
            .instructions
            .iter()
            .enumerate()
            .map(|(i, s)| site_json(i, s))
            .collect::<Vec<_>>()
            .join(",");
        return Ok((
            format!(
                r#"{{"function":{},"target":"arm64","source_blake3":"{}","region_blake3":"{}","entry":{},"entry_obligations":{},"span_analysis":{},"conditional_validations":[{validations}],"boundary":{{"entries":{cases},"input_locations":{inputs},"result_locations":{outputs},"moves":null,"spills":null,"checks":null,"cycles":null}},"proved":false,"linked":false,"selectable":false,"pilot_cases":{cases},"expected_cases":{oracles},"graph_budget":{steps},"pilot_budget":{pilot},"open":[{}],"diagnostics":{},"code":[{sites}]{private}}}"#,
                jstr(name),
                blake3_hex(source.as_bytes()),
                blake3_hex(graph.as_bytes()),
                strings(entry),
                strings(&report.premises),
                jstr(status),
                open.map(jstr).join(","),
                strings(&report.diagnostics)
            ),
            clean,
        ));
    }
    let mut text = format!(
        "{name} arm64, inspection only, unproved and unlinked\nPilot comparisons {cases}, supplied expectations {oracles}\n{}\n",
        entry.join("\n")
    );
    writeln!(
        text,
        "{cases} entries, {inputs} input and {outputs} result locations, caller costs unknown"
    )
    .unwrap();
    writeln!(text, "Span analysis {status}").unwrap();
    for premise in &report.premises {
        writeln!(text, "  requires {premise}").unwrap()
    }
    if let Some((image, at)) = region.call_image().zip(region.call_map()) {
        writeln!(
            text,
            "Proposed direct words {image:08x?}\nCharged to direct word indices {at:?}\nCharged expansion follows"
        )
        .unwrap();
    }
    for v in &report.validations {
        writeln!(text,"  conditional validation of {} at +{}..+{} fallthrough, stride {} elements, {} replays",
                v.view,v.start,v.exit,v.stride,v.replays).unwrap();
        for predicate in &v.predicates {
            writeln!(text, "    {predicate}").unwrap();
        }
    }
    for (i, s) in report.instructions.iter().enumerate() {
        if let Some(label) = &s.label {
            writeln!(text, "{label}:").unwrap()
        }
        writeln!(
            text,
            "+{:04} {:08x} {}  reads {:?} writes {:?} live {:?} visits {}",
            4 * i,
            s.word,
            s.text,
            s.reads,
            s.writes,
            s.inputs,
            s.visits
        )
        .unwrap();
        if let Some(add) = &s.expanded {
            writeln!(text, "  expands to {add}").unwrap();
        }
        if !s.required_names.is_empty() {
            writeln!(text, "  requires {}", s.required_names.join(", ")).unwrap();
        }
        if let Some(origin) = &s.flag_origin {
            writeln!(text, "  flags from {origin}").unwrap()
        }
        if let Some(g) = s.guard {
            writeln!(text, "  unchanged guard operands from +{g}").unwrap()
        }
        if let Some(l) = &s.loan {
            writeln!(text,"  conditional {} slot 0 stride {} from +{}..+{} fallthrough, reload +{} lane {}, add +{} into {} ({} bytes per element)",l.source,l.stride,l.start,l.exit,l.reload,l.lane,l.add,l.target,l.element_bytes).unwrap()
        }
        if !s.zero_extends.is_empty() {
            writeln!(text, "  zero extends {:?}", s.zero_extends).unwrap()
        }
        if let Some(m) = &s.memory {
            writeln!(
                text,
                "  {} {} bytes {} offset {:+} update {:?}, local extent {}",
                if m.store { "store" } else { "load" },
                m.bytes,
                m.view.as_deref().unwrap_or("?"),
                m.offset,
                m.update,
                m.extent
            )
            .unwrap();
            if let Some(t) = &m.tuple {
                writeln!(
                    text,
                    "  tuple v{} through v{}, {} fields, {} bytes per lane, {} bytes per register",
                    t.first,
                    t.first + t.count - 1,
                    t.fields,
                    t.lane_bytes,
                    t.register_bytes
                )
                .unwrap();
            }
            if let Some(span) = &m.conditional {
                writeln!(
                    text,
                    "  conditional {} from offsets {:?}, {} replays",
                    span.rule, span.producer_offsets, s.visits
                )
                .unwrap();
                writeln!(text, "    {}", span.requires).unwrap()
            } else {
                writeln!(text, "  span open").unwrap()
            }
        }
        for e in &s.edges {
            let to = e.to.map_or_else(String::new, |pc| format!(" +{}", pc * 4));
            writeln!(
                text,
                "  {}{to} missing {:?} nonempty {:?} visits {}",
                e.kind, e.missing, e.nonempty, e.visits
            )
            .unwrap()
        }
    }
    for d in &report.diagnostics {
        writeln!(text, "unresolved {d}").unwrap()
    }
    writeln!(text, "Open obligations include {}", open.join(", ")).unwrap();
    Ok((text, clean))
}
pub(super) fn query(args: &[String], json: bool) -> i32 {
    let usage = "usage: laser query region <file.lsrk> (<graph.lsrm> | --place-arm64=fn[,local=xN...][,minlen@wN]) [--replay cases [--budgets graph pilot]] [--strict] [--json | --listing | --value-input [--caller name [--clients fn,... | --project-clients module.fn,...]] | --loan-proof source reload-byte lane target access-byte | (--interval-proof | --interval-bounds) table source reload-byte lane target access-byte]";
    let mut values = None;
    let mut proof = None;
    let mut strict = false;
    let mut budgets = None;
    let mut replay = None;
    let mut fields = vec![];
    let mut it = args.iter().map(String::as_str);
    let positive = |s: Option<&str>| s.and_then(|s| s.parse::<u64>().ok()).filter(|n| *n > 0);
    while let Some(a) = it.next() {
        match a {
            s if s.starts_with(crate::region_input::PLACE) && fields.len() == 1 => fields.push(s),
            "--listing"
                if !json && args.len() == 3 && args[1].starts_with(crate::region_input::PLACE) =>
            {
                values = Some(Values::Listing)
            }
            "--value-input" if !json && args.len() == 3 => values = Some(Values::Body),
            "--value-input" if !json && matches!(args.len(), 5 | 7) => {
                let (Some("--caller"), Some(name)) = (it.next(), it.next()) else {
                    eprintln!("{usage}");
                    return 2;
                };
                if name.starts_with('-') {
                    eprintln!("{usage}");
                    return 2;
                }
                values = Some(if args.len() == 7 {
                    let (Some(mode @ ("--clients" | "--project-clients")), Some(list)) =
                        (it.next(), it.next())
                    else {
                        eprintln!("{usage}");
                        return 2;
                    };
                    if list.split(',').any(|n| n.is_empty() || n.starts_with('-')) {
                        eprintln!("{usage}");
                        return 2;
                    }
                    if mode == "--project-clients" {
                        Values::Project(name, list)
                    } else {
                        Values::Clients(name, list)
                    }
                } else {
                    Values::Caller(name)
                });
            }
            "--json" if proof.is_none() => (),
            "--loan-proof" | "--interval-proof" | "--interval-bounds"
                if !json && proof.is_none() =>
            {
                let table = if a != "--loan-proof" {
                    it.next().map(|name| (name, a == "--interval-proof"))
                } else {
                    None
                };
                let Some(mut q) = request(&mut it) else {
                    eprintln!("{usage}");
                    return 2;
                };
                q.table = table;
                proof = Some(q);
            }
            "--strict" if !strict => strict = true,
            "--replay" if replay.is_none() => {
                let Some(path) = it.next().filter(|s| !s.starts_with('-')) else {
                    eprintln!("{usage}");
                    return 2;
                };
                replay = Some(path);
            }
            "--budgets" if budgets.is_none() => {
                let (Some(g), Some(p)) = (positive(it.next()), positive(it.next())) else {
                    eprintln!("{usage}");
                    return 2;
                };
                budgets = Some((g, p))
            }
            s if !s.starts_with('-') => fields.push(s),
            _ => {
                eprintln!("{usage}");
                return 2;
            }
        }
    }
    let [file, graph] = fields.as_slice() else {
        eprintln!("{usage}");
        return 2;
    };
    if replay.is_none() && budgets.is_some() {
        eprintln!("{usage}");
        return 2;
    }
    match inspect(
        file,
        graph,
        replay,
        budgets.unwrap_or((1_000_000, 1_000_000)),
        json,
        proof,
        values,
    ) {
        Ok((s, clean)) => {
            println!("{s}");
            i32::from(strict && !clean)
        }
        Err(e) => {
            if json {
                println!(
                    r#"{{"error":{},"selectable":false,"proved":false,"linked":false}}"#,
                    jstr(&e)
                )
            } else {
                eprintln!("region: {e}")
            }
            1
        }
    }
}
