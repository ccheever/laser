//! @ref LLP 0049.009.001#revision — qualify in the graph, prove
//! within a unit, publish only after all the siblings still match.
use super::*;
use std::collections::BTreeSet;

fn check_graph(path: &Path, lean: &Path, dir: &Path) -> Result<Vec<BoundModule<'static>>, String> {
    BoundModule::check_graph(path, lean, dir, |m, deps| {
        // Include the exact filtered K slots, modes and projected arguments.
        // A build-local identity, never used as a persistent cache format.
        let mut interface = SunfishCache::compute_lsri_bytes(m);
        let mut native = laser_ir::native_k_interface(m);
        // LSRI above already commits to both contracts without spans.
        // A private body edit mustn't perturb another function's signature.
        for f in native.functions.values_mut() {
            f.requires.clear();
            f.ensures.clear();
        }
        interface.extend_from_slice(format!("\nnative-k-v1:{native:?}").as_bytes());
        (
            SunfishCache::compute_normalized_ir_hash(m, deps),
            blake3_hex(&interface),
        )
    })
}

fn unchanged(path: &Path, modules: &[BoundModule<'_>]) -> Result<(), String> {
    for unit in modules {
        let file = path.with_file_name(format!("{}.lsrk", unit.module().name));
        if !fs::symlink_metadata(&file).map_err(io)?.is_file()
            || fs::read(&file).map_err(io)? != unit.source().as_bytes()
        {
            return Err(format!("{} changed during machine proof", file.display()));
        }
    }
    Ok(())
}

pub(super) fn build(
    settings: &mut Settings<'_>,
    path: &Path,
    initial: &str,
    lean: &Path,
    portable: bool,
    only: Option<&str>,
    operation: Option<&str>,
) -> Result<(String, String), String> {
    if portable && only.is_some() {
        return Err("--asm-only requires --prove-asm".into());
    }
    let start = Instant::now();
    let stage = settings.stage;
    let modules = check_graph(path, lean, &stage.temp(""))?;
    settings.inline.check(settings, &modules)?;
    let entry = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid entry")?;
    let mut declared = BTreeSet::new();
    for unit in &modules {
        let name = &unit.module().name;
        if name == "laser_rt" || !is_valid_symbol_prefix(name) {
            return Err(format!("invalid module for native selection: {name}"));
        }
        if name == entry && unit.source() != initial {
            return Err("entry changed during discovery".into());
        }
        for alt in unit.variants() {
            if !declared.insert(format!("{name}.{}", alt.function())) {
                return Err("expected one Arm64 machine body per selection".into());
            }
        }
    }
    if !portable && declared.is_empty() {
        return Err("expected at least one machine declaration in the project".into());
    }
    let (terminal, route) = match operation {
        Some(root) if only.is_none() && !portable => {
            let (name, route) = resolve(&modules, entry, root)?;
            (Some(name), route)
        }
        Some(_) => return Err("--asm-for needs exclusive proved selection".into()),
        None => (None, String::new()),
    };
    let requested = match terminal.as_deref().or(only) {
        Some(list) => {
            let mut set = BTreeSet::new();
            for name in list.split(',') {
                if !declared.contains(name) {
                    return Err(format!(
                        "--asm-only requires a declared module.function, got {name:?}"
                    ));
                }
                set.insert(name.to_owned());
            }
            set
        }
        None if portable => BTreeSet::new(),
        None => declared,
    };
    for view in &settings.views {
        view.check(&modules)?;
    }
    let mut plan = if settings.value_calls {
        Some(laser_emit_c::emit::validate_value_graph(
            &modules,
            settings.pairs.ok_or("missing --value-result")?,
            settings.prefix,
        )?)
    } else {
        None
    };
    if let Some(request) = settings.unroll {
        plan.as_mut().ok_or("missing value plan")?.unroll(
            request,
            settings
                .loop_words
                .as_ref()
                .ok_or("missing loop provider")?
                .provider,
        )?;
    }
    let schedule = plan.as_ref().and_then(|plan| plan.schedule());
    if let Some(s) = schedule {
        let (module, name) = s.root.split_once('.').ok_or("missing requested function")?;
        let caller = format!("{module}.value_{name}");
        if !settings
            .caller
            .is_some_and(|v| v.split(',').any(|n| n == s.root))
            || !settings
                .loop_words
                .as_ref()
                .is_some_and(|q| q.caller == caller)
        {
            return Err(format!(
                "--unroll-loop requires --emit-caller {} and --require-loop-words {caller}=...",
                s.root
            ));
        }
    }
    let mut routes = vec![];
    let mut patterns = std::collections::BTreeMap::new();
    let mut actual = BTreeSet::new();
    let mut objects = Vec::new();
    let mut demanded = None;
    let mut reports = Vec::new();
    let mut packets = Vec::new();
    let mut identity = format!("{entry}:{}:{}:{route}", settings.prefix, settings.force);
    for unit in &modules {
        let name = &unit.module().name;
        let chosen = unit
            .variants()
            .iter()
            .map(|a| a.function())
            .filter(|f| requested.contains(&format!("{name}.{f}")))
            .collect::<Vec<_>>()
            .join(",");
        let witness = stage.temp(&format!("{name}.lsrw"));
        let result = emit(
            settings,
            plan.as_ref(),
            unit,
            &witness,
            None,
            chosen.is_empty(),
            Some(&chosen),
            Instant::now(),
        )
        .map_err(|e| format!("{name}.lsrk: {e}"))?;
        if let Some(table) = result.packets {
            packets.push(table);
        }
        routes.extend(result.edges);
        for (function, words) in result.selected {
            if settings.loop_words.as_ref().is_some_and(|q| {
                q.provider
                    .split('+')
                    .any(|p| p == format!("{name}.{function}"))
            }) && unit.variants().iter().any(|v| {
                v.function() == function
                    && v.fixed()
                        .is_some_and(|leaf| leaf.block() && leaf.inline_requested())
            }) {
                if patterns.values().any(|w| *w == words) {
                    return Err("distinct loop providers have identical words".into());
                }
                patterns.insert(format!("{name}.{function}"), words.clone());
            }
            if terminal.as_deref() == Some(&format!("{name}.{function}")) {
                demanded = Some(words);
            }
            if !actual.insert(format!("{name}.{function}")) {
                return Err("duplicate machine selection in proof evidence".into());
            }
        }
        objects.push((result.object, result.digest));
        reports.push(result.report);
        identity.push_str(&result.identity);
    }
    if actual != requested {
        return Err("machine proof evidence differs from requested selections".into());
    }
    routes.sort();
    if settings.value_calls {
        let participants: BTreeSet<_> = routes
            .iter()
            .flat_map(|site| &site.edge)
            .map(String::as_str)
            .collect();
        for item in settings.pairs.unwrap().split(',') {
            if !participants.contains(item) {
                return Err(format!("--value-calls isolated or unknown function {item}"));
            }
        }
    }
    let cycles = settings
        .loop_words
        .iter()
        .flat_map(|q| q.provider.split('+'))
        .map(|name| {
            patterns.get(name).map(Vec::as_slice).ok_or_else(|| {
                format!("--require-loop-words needs a selected inline block for {name}")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let graph = blake3_hex(identity.as_bytes());
    // @ref LLP 0049.012.004#revision — a reference graph has
    // its own witnesses. Its modules never enter the native plan.
    let mut reference = None;
    let mut ref_report = String::new();
    let root = operation.map(|name| format!("{entry}.{name}"));
    let pack = |paths| {
        native::pack(
            settings,
            &modules,
            paths,
            &graph,
            root.as_deref().zip(demanded.as_deref()),
            &routes,
            &cycles,
            schedule,
        )
    };
    let early = if settings.linked.is_some() {
        Some(pack(std::mem::take(&mut objects))?)
    } else {
        None
    };
    let evidence = early.as_ref().and_then(|(_, e)| e.as_ref());
    if settings.linked.is_some() && evidence.is_none() {
        return Err("missing linked fold".into());
    }
    let model = if let Some(names) = settings.caller {
        let mut frozen = None;
        if let Some(old) = settings.reference {
            let begin = Instant::now();
            if path.canonicalize().map_err(io)? == old.canonicalize().map_err(io)? {
                return Err("--model-reference must name a separate K entry".into());
            }
            let dir = stage.temp("model-reference");
            fs::create_dir(&dir).map_err(io)?;
            let units =
                check_graph(old, lean, &dir).map_err(|e| format!("--model-reference: {e}"))?;
            let reference_model = caller::reference(old, &units, &dir, names, settings.pin)?;
            let action = if reference_model.pinned {
                "Matched pinned"
            } else {
                "Discovered"
            };
            ref_report = format!(" {action} reference {}.", reference_model.id);
            frozen = Some((reference_model, begin.elapsed().as_secs_f64() * 1000.));
            reference = Some((old, units));
        }
        let model = caller::export(
            &modules,
            names,
            settings.model_eq,
            settings.open_calls,
            packets,
            &graph,
            frozen,
            &settings.views,
            schedule,
            evidence,
        )
        .map_err(|e| format!("--emit-caller: {e}"))?;
        caller::replay(&model, &stage.temp("caller-model.lean")).map_err(|e| match settings.model_eq {
            Some(pairs) if !settings.views.is_empty() => format!("Combined caller replay inconclusive (--require-model-eq {pairs}, --fixed-view). See Lean obligation below: {e}"),
            None if !settings.views.is_empty() => format!("Caller replay inconclusive (--fixed-view requires a successful result for all inputs of the requested width and all fuel): {e}"),
            Some(pairs) => format!("--require-model-eq {pairs}: caller replay inconclusive (45 s and 65536 output bytes for the file, 1100000 heartbeats per comparison): {e}"),
            None => e,
        })?;
        write(&stage.out.join("caller.lean"), &model.script)?;
        let digest = blake3_hex(model.script.as_bytes());
        let roots = model.roots;
        let bindings = model.bindings;
        format!(
            r#""caller_model":{{"file":"caller.lean","roots":{roots},{bindings}"blake3":"{digest}","scope":"typed_ir","substitution":"lean4"}},"#
        )
    } else {
        String::new()
    };
    if let (Some((_, path)), Some(e)) = (settings.linked, evidence)
        && blake3_hex(&fs::read(path).map_err(io)?) != e.digest
    {
        return Err("--require-linked-fold image changed during replay".into());
    }
    let (native, _) = match early {
        Some(done) => done,
        None => pack(objects)?,
    };
    let archive = blake3_hex(&fs::read(&stage.archive).map_err(io)?);
    let choices = actual.into_iter().collect::<Vec<_>>();
    let report = format!(
        concat!(
            r#"{{{}"entry":{},"selected":{:?},"graph_blake3":"{}","archive_blake3":"{}","#,
            r#""caller_verified":false,"linked_verified":false,"modules":[{}],"elapsed_ms":{:.3}}}"#
        ),
        format!("{route}{native}{model}"),
        jstr(entry),
        choices,
        graph,
        archive,
        reports.join(","),
        start.elapsed().as_secs_f64() * 1000.
    );
    write(&stage.out.join("selection.json"), &report)?;
    unchanged(path, &modules)?;
    if let Some((path, units)) = reference {
        unchanged(path, &units).map_err(|e| format!("--model-reference: {e}"))?;
    }
    let summary = format!(
        "Checked {} K modules. Arm64 model results {choices:?}. Inspect the linked caller separately.",
        modules.len()
    );
    let summary = if settings.entries.is_some() {
        format!(
            "{summary} Matched the requested linked entry bytes and call policies. Runtime binding remains unchecked."
        )
    } else if settings.linked.is_some() {
        format!(
            "{summary} Replayed the named linked fold from its entry. Caller binding remains unchecked."
        )
    } else {
        summary
    };
    let summary = match settings.model_eq {
        Some(pairs) => format!(
            "{summary}{ref_report} Equal optional typed IR results for {pairs} including preconditions. Equality alone does not prove success."
        ),
        None => summary,
    };
    let summary = if settings.views.is_empty() {
        summary
    } else {
        format!(
            "{summary} Proved typed IR success at the requested fixed extents. The native ABI remains trusted."
        )
    };
    Ok((report, summary))
}

// @ref LLP 0049.010.002#revision — ordinary successful returns only.
// This records source edges. Inlining may remove the corresponding calls.
fn line(x: Option<usize>) -> String {
    x.map_or_else(|| "null".into(), |n| n.to_string())
}

fn resolve(
    modules: &[BoundModule<'_>],
    entry: &str,
    root: &str,
) -> Result<(String, String), String> {
    use laser_ir::forward::Target;
    let get = |name: &str| {
        modules
            .iter()
            .find(|m| m.module().name == name)
            .ok_or("missing provider")
    };
    let mut unit = get(entry)?;
    let mut f = unit
        .module()
        .functions
        .iter()
        .find(|f| f.name == root && f.is_pub && f.export_abi)
        .ok_or_else(|| format!("--asm-for requires a public operation in {entry}: {root}"))?;
    let mut seen = BTreeSet::new();
    let mut edges = vec![];
    loop {
        let m = unit.module();
        let name = format!("{}.{}", m.name, f.name);
        if !seen.insert(name.clone()) {
            return Err(format!("--asm-for cycle at {name}"));
        }
        if unit.variants().iter().any(|a| a.function() == f.name) {
            let report = format!(
                r#""operation":{{"root":{},"edges":[{}],"terminal":{},"terminal_id":{}}},"#,
                jstr(root),
                edges.join(","),
                jstr(&name),
                f.id.0
            );
            return Ok((name, report));
        }
        let call = m.returned_call(f.id).ok_or_else(|| {
            format!("--asm-for {root}: {name} must return one direct call or declare an Arm64 body")
        })?;
        let (next, target) = match call.target {
            Target::Local(id) => (unit, m.func(id)),
            Target::Imported(i) => {
                let provider = get(&i.module)?;
                let target = provider
                    .module()
                    .imported_target(i)
                    .ok_or("inconsistent imported signature")?;
                (provider, target)
            }
        };
        let callee = format!("{}.{}", next.module().name, target.name);
        edges.push(format!(
            r#"{{"caller":{},"id":{},"k_line":{},"lowered_span":[{},{}],"callee":{},"callee_id":{}}}"#,
            jstr(&name),
            f.id.0,
            line(unit.k_line(call.span.start)),
            call.span.start,
            call.span.end,
            jstr(&callee),
            target.id.0
        ));
        unit = next;
        f = target;
    }
}

// @ref LLP 0049.010.000#revision — expose the mapping to proof-only
// call numbers. A consumer must never count these as elided guards.
pub(super) fn return_reports(unit: &BoundModule<'_>, stage: &Bundle) -> Result<String, String> {
    let mut proofs = vec![];
    for proof in unit.return_proofs() {
        let root = proof.frames.last().ok_or("empty return proof")?;
        let base = format!("{}.return-{}", unit.module().name, root.original_id);
        let file = format!("{base}.lsrw");
        if fs::read(stage.temp(&file)).map_err(io)? != proof.witness.as_bytes() {
            return Err("return witness changed during verification".into());
        }
        write(&stage.out.join(&file), &proof.witness)?;
        write(&stage.out.join(format!("{base}.json")), &proof.verdict)?;
        let frames = proof
            .frames
            .iter()
            .map(|f| {
                let call = match f.call {
                    Some((a, b, id)) => {
                        format!(
                            r#"{{"lowered_span":[{a},{b}],"replay_site":{id},"k_line":{}}}"#,
                            line(f.call_line)
                        )
                    }
                    None => "null".into(),
                };
                format!(
                    concat!(
                        r#"{{"function":{},"original_id":{},"replay_id":{},"k_line":{},"call":{},"#,
                        r#""ir_blake3":"{}","interface_blake3":"{}"}}"#
                    ),
                    jstr(&f.qualified),
                    f.original_id,
                    f.replay_id,
                    line(f.function_line),
                    call,
                    f.ir_hash,
                    f.interface
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        proofs.push(format!(
            concat!(
                r#"{{"claim":"normal_return","elision":false,"file":{},"#,
                r#""witness_blake3":"{}","verdict_blake3":"{}","frames":[{}]}}"#
            ),
            jstr(&file),
            blake3_hex(proof.witness.as_bytes()),
            blake3_hex(proof.verdict.as_bytes()),
            frames
        ));
    }
    Ok(proofs.join(","))
}
