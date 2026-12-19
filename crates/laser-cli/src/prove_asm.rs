//! @ref LLP 0046.023#revision — independently check portable K and
//! every selected word sequence before opening the output bundle.
use crate::{
    jstr,
    native_bundle::{Bundle, io, write},
};
use laser_emit_c::{
    EmitOptions, ProvedAssembly, cc_driver, emit_portable_blocks, emit_proved_assembly,
    is_valid_symbol_prefix,
};
use laser_sunfish::{SunfishCache, blake3_hex};
use laser_verify::BoundModule;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

mod caller;
mod entries;
mod entry;
pub(crate) use entry::query;
mod fixed_view;
mod graph;
mod image;
mod inline_edges;
mod native;
mod object_leaf;

// @ref LLP 0046.031#revision — report the exact sites replaced by
// each guard. Mixed units never appear as one aggregate element count.
pub(crate) fn describe_views(
    layout: &[laser_syntax::compact::MachineInput],
    registers: &[laser_syntax::compact::MachineLocation],
    sites: Option<(&[u32], &[usize])>,
    json: bool,
) -> String {
    let views=layout.iter().zip(registers).enumerate().filter(|(_, (p,_))|p.unit!=0)
        .map(|(i,(p,r))|{
            let n=p.elements();
            let unit=p.unit;
            if !json {return format!("arg {i} {r} {n} elements of {unit} bytes")}
            let ids=sites.map(|(all,params)|{
                let selected=all.iter().zip(params).filter_map(|(&id,&a)|(a==i).then_some(id)).collect::<Vec<_>>();
                format!(r#","guarded_sites":{selected:?}"#)
            }).unwrap_or_default();
            format!(r#"{{"parameter":{i},"register":"{r}","element_bytes":{unit},"prefix_elements":{n},"prefix_bytes":{}{ids}}}"#,p.bytes)
        }).collect::<Vec<_>>().join(", ");
    if json {
        format!(r#","views":[{views}]"#)
    } else {
        format!(" ({views})")
    }
}

// @ref LLP 0049.008#proposal — join site IDs only within the selected function.
// A mask refusal is portable evidence. The selected body can replace
// a group of its sites with one check at the boundary.
fn obligations(verified: &BoundModule<'_>, proof: Option<&ProvedAssembly<'_>>) -> String {
    let selections = proof.map_or(&[][..], |p| p.selections());
    verified
        .residuals()
        .iter()
        .map(|(r, line)| {
            let selected = selections.iter().find(|s| s.function == r.fn_name);
            let disposition = match (r.site_id, selected) {
                (None, _) => "function_note",
                (Some(id), Some(s)) if s.guarded_sites.contains(&id) => "prefix_guard",
                (Some(id), Some(s))
                    if s.reverse
                        .as_ref()
                        .is_some_and(|v| v.displaced.contains(&id)) =>
                {
                    "reverse_model"
                }
                _ => "portable",
            };
            let site = r.site_id.map_or_else(|| "null".into(), |v| v.to_string());
            let line = line.map_or_else(|| "null".into(), |v| v.to_string());
            format!(
                concat!(
                    r#"{{"fn":{},"fn_id":{},"site_id":{},"k_line":{},"disposition":{},"#,
                    r#""site_kind":{},"reason_code":{},"detail":{},"hint":{}}}"#
                ),
                jstr(&r.fn_name),
                r.fn_id,
                site,
                line,
                jstr(disposition),
                jstr(r.site_kind),
                jstr(r.reason.code()),
                jstr(&r.detail),
                jstr(&r.hint)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn build(
    args: &[String],
    path: &Path,
    prefix: &str,
    lean: &Path,
    json: bool,
) -> Result<(), String> {
    if !cfg!(all(
        target_arch = "aarch64",
        any(target_os = "macos", target_os = "linux")
    )) {
        return Err("expected a native Arm64 host on macOS or Linux".into());
    }
    let start = Instant::now();
    let module = path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| *s != "laser_rt" && is_valid_symbol_prefix(s))
        .ok_or("expected a named K module")?;
    let value = |flag: &str| {
        args.windows(2)
            .find(|pair| pair[0] == flag)
            .map(|pair| pair[1].as_str())
    };
    let record = value("--inline-record");
    let force = args.iter().any(|a| a == "--force-all-checks");
    let stage = Bundle::new(
        value("--emit-abi").map(Path::new),
        value("--static-lib").map(Path::new),
    )?;
    let src = fs::read_to_string(path).map_err(io)?;
    let graph = laser_syntax::compact::has_native_import(&src);
    let pairs = value("--value-result");
    let group = value("--codegen-group");
    let leaves = value("--require-object-leaf");
    let no_builtins = args.iter().any(|a| a == "--group-no-builtins");
    if no_builtins && group.is_none() {
        return Err("--group-no-builtins needs --codegen-group".into());
    }
    let value_calls = args.iter().any(|a| a == "--value-calls");
    if value_calls && (pairs.is_none() || force) {
        return Err("--value-calls needs --value-result without --force-all-checks".into());
    }
    let loop_words = value("--require-loop-words")
        .map(LoopWords::parse)
        .transpose()?;
    if !graph && (loop_words.is_some() || group.is_some() || leaves.is_some() || pairs.is_some()) {
        return Err(
            "--require-loop-words, --value-result, --codegen-group and --require-object-leaf need a checked K import graph".into(),
        );
    }
    let caller = value("--emit-caller");
    if caller.is_some() && !graph {
        return Err("--emit-caller needs a checked K import graph".into());
    }
    let unroll = value("--unroll-loop");
    if loop_words
        .as_ref()
        .is_some_and(|q| q.inner || q.provider.contains('+'))
        && (unroll.is_some() || value("--asm-for").is_some())
    {
        return Err("loop packet lists exclude --unroll-loop and --asm-for, as does @inner".into());
    }
    if unroll.is_some()
        && (!graph
            || !value_calls
            || caller.is_none()
            || loop_words.is_none()
            || value("--asm-for").is_some())
    {
        return Err("--unroll-loop needs --emit-caller, --value-calls and --require-loop-words without --asm-for".into());
    }
    let linked = match value("--require-linked-fold") {
        None => None,
        Some(arg) => {
            if unroll.is_none() || !cfg!(target_os = "macos") {
                return Err("--require-linked-fold needs --unroll-loop on Darwin Arm64".into());
            }
            let bad = "--require-linked-fold expects zero=IMAGE or raw=IMAGE";
            let (kind, file) = arg.split_once('=').ok_or(bad)?;
            if !matches!(kind, "zero" | "raw") || file.is_empty() {
                return Err(bad.into());
            }
            Some((kind == "zero", Path::new(file)))
        }
    };
    let machine = value("--machine-entry");
    if machine.is_some() && (graph || !cfg!(target_os = "macos")) {
        return Err("--machine-entry needs standalone K on Darwin Arm64".into());
    }
    let entries = entries::Request::parse(
        value("--require-linked-entries").filter(|_| machine.is_none()),
        value("--require-linked-call"),
        graph,
        leaves,
        loop_words.as_ref(),
        linked.is_some(),
    )?;
    let mut settings = Settings {
        inline: inline_edges::Plan::parse(value("--inline-edge"), group, value_calls)?,
        no_builtins,
        entries,
        linked,
        unroll,
        views: fixed_view::parse(value("--fixed-view"), caller, pairs)?,
        caller,
        open_calls: args.iter().any(|a| a == "--open-calls"),
        model_eq: value("--require-model-eq"),
        reference: value("--model-reference").map(Path::new),
        pin: value("--require-model-reference-id"),
        value_calls,
        loop_words,
        pairs,
        group,
        leaves,
        prefix,
        force,
        graph,
        stage: &stage,
        record,
    };
    let portable = args.iter().any(|a| a == "--portable-blocks");
    let only = value("--asm-only");
    let operation = value("--asm-for");
    if operation.is_some() && !graph {
        return Err("--asm-for requires a K import graph".into());
    }
    if graph {
        if record.is_some() || value("--storage").is_some() {
            return Err("K import selection excludes --inline-record and --storage".into());
        }
        let (report, summary) =
            graph::build(&mut settings, path, &src, lean, portable, only, operation)?;
        if let Some(request) = &settings.entries {
            request.unchanged()?;
        }
        stage.publish()?;
        println!("{}", if json { report } else { summary });
        return Ok(());
    }
    // @ref LLP 0049.009.000#revision — one checked provider, two source identities.
    let storage = value("--storage")
        .map(|s| {
            let caller = Path::new(s);
            let sibling = caller.with_file_name(path.file_name().unwrap());
            if sibling.canonicalize().map_err(io)? != path.canonicalize().map_err(io)? {
                return Err("storage requires its actual sibling provider".to_string());
            }
            Ok((caller, fs::read_to_string(caller).map_err(io)?))
        })
        .transpose()?;
    let witness = stage.temp("portable.lsrw");
    let verified = BoundModule::check(module, &src, lean, &witness, |m, beam| {
        let ir = SunfishCache::compute_normalized_ir_hash(m, &[]);
        let spec = if m.pointer_width.is_some() {
            blake3_hex(&SunfishCache::compute_lsri_bytes(m))
        } else {
            blake3_hex(beam.as_bytes())
        };
        (ir, spec)
    })?;
    // @ref LLP 0049.019.001#trial — the public definition itself must
    // be the selected procedure. No downstream fallback or C wrapper.
    if let Some(file) = machine {
        let report = entry::build(
            &stage,
            &verified,
            Path::new(file),
            prefix,
            value("--require-linked-entries").map(Path::new),
            value("--commute-edits"),
            args.iter().any(|a| a == "--observe-values"),
            json,
        )?;
        if fs::read(path).map_err(io)? != src.as_bytes()
            || fs::read(&witness).map_err(io)? != verified.witness().as_bytes()
        {
            return Err("portable entry or witness changed during proof".into());
        }
        stage.publish()?;
        println!("{report}");
        return Ok(());
    }
    let result = emit(
        &mut settings,
        None,
        &verified,
        &witness,
        storage.as_ref(),
        portable,
        only,
        start,
    )?;
    if fs::read(path).map_err(io)? != src.as_bytes() {
        return Err("source changed during machine proof".into());
    }
    if let Some((caller, text)) = storage
        && fs::read(caller).map_err(io)? != text.as_bytes()
    {
        return Err("storage source changed during build".into());
    }
    stage.publish()?;
    println!("{}", if json { result.report } else { result.summary });
    Ok(())
}

pub(crate) struct LoopWords<'a> {
    caller: &'a str,
    provider: &'a str,
    limit: Option<usize>,
    inner: bool,
}

impl<'a> LoopWords<'a> {
    pub(crate) fn parse(s: &'a str) -> Result<Self, String> {
        let error = "--require-loop-words expects module.caller=module.provider[+module.provider...][@positive_limit|@inner:positive_limit]";
        let (caller, rest) = s.split_once('=').ok_or(error)?;
        let (provider, limit, inner) = if let Some((p, n)) = rest.split_once('@') {
            let inner = n.strip_prefix("inner:");
            let n = inner.unwrap_or(n);
            let bound = n
                .parse::<usize>()
                .ok()
                .filter(|&v| v > 0 && v.to_string() == n)
                .ok_or(error)?;
            (p, Some(bound), inner.is_some())
        } else {
            (rest, None, false)
        };
        if provider.split('+').count() > 32 {
            return Err("--require-loop-words accepts at most 32 packets".into());
        }
        for name in std::iter::once(caller).chain(provider.split('+')) {
            if !name
                .split_once('.')
                .is_some_and(|(m, f)| is_valid_symbol_prefix(m) && is_valid_symbol_prefix(f))
            {
                return Err(error.into());
            }
        }
        Ok(Self {
            caller,
            provider,
            limit,
            inner,
        })
    }
}

#[test]
fn loop_provider_lists_are_bounded_and_qualified() {
    let parse = |s: &str| LoopWords::parse(s).is_ok();
    let list = |n| format!("m.f={}@28", vec!["m.p"; n].join("+"));
    assert!(parse(&list(32)));
    assert!(parse("m.f=m.p@inner:1"));
    assert!(parse("m.f=m.p+m.q@inner:41"));
    assert!(!parse(&list(33)));
    for bad in [
        "m.f=+m.p",
        "m.f=m.p+",
        "m.f=m.p++m.q",
        "m.f=m.p+q",
        "m.f=m.p+m.q@0",
        "m.f=m.p@inner:0",
        "m.f=m.p@inner:01",
        "m.f=m.p@inner:",
        "m.f=m.p@inner:1@2",
        "m.f=m.p@inner:inner:3",
    ] {
        assert!(!parse(bad), "{bad}");
    }
}

struct Settings<'a> {
    inline: inline_edges::Plan,
    no_builtins: bool,
    entries: Option<entries::Request<'a>>,
    linked: Option<(bool, &'a Path)>,
    unroll: Option<&'a str>,
    views: Vec<fixed_view::View<'a>>,
    model_eq: Option<&'a str>,
    reference: Option<&'a Path>,
    pin: Option<&'a str>,
    caller: Option<&'a str>,
    open_calls: bool,
    loop_words: Option<LoopWords<'a>>,
    value_calls: bool,
    pairs: Option<&'a str>,
    group: Option<&'a str>,
    leaves: Option<&'a str>,
    prefix: &'a str,
    force: bool,
    graph: bool,
    stage: &'a Bundle,
    record: Option<&'a str>,
}

struct Unit {
    packets: Option<caller::Packets>,
    edges: Vec<laser_emit_c::emit::ValueSite>,
    report: String,
    summary: String,
    object: PathBuf,
    identity: String,
    selected: Vec<(String, Vec<u32>)>,
    digest: String,
}

fn emit(
    settings: &mut Settings<'_>,
    plan: Option<&laser_emit_c::emit::ValuePlan<'_>>,
    verified: &BoundModule<'_>,
    witness: &Path,
    storage: Option<&(&Path, String)>,
    portable_only: bool,
    only: Option<&str>,
    start: Instant,
) -> Result<Unit, String> {
    let Settings {
        prefix,
        force,
        graph,
        stage,
        record,
        group,
        ..
    } = *settings;
    let module = &verified.module().name;
    let evidence = |name: &str| {
        if graph {
            stage.out.join(format!("{module}.{name}"))
        } else {
            stage.out.join(name)
        }
    };
    let source = blake3_hex(verified.source().as_bytes());
    let ir = verified.ir_hash();
    let mask = verified.mask();
    let opts = EmitOptions {
        inline_edges: settings.inline.for_module(module, false),
        value_inline_edges: settings.inline.for_module(module, true),
        force_all_checks: force,
        external_rt_h: true,
        symbol_prefix: prefix.into(),
        ..Default::default()
    };
    // @ref LLP 0046.025#revision — the portable control has the
    // same verifier and staging policy, with no machine claim.
    let mut pair_options = opts.clone();
    pair_options.inline_edges.clear();
    let proof_start = Instant::now();
    let proof = if portable_only {
        None
    } else {
        Some(ProvedAssembly::check(
            verified,
            only,
            &stage.temp(&format!("{module}.check.lean")),
            blake3_hex,
        )?)
    };
    let (mut bundle, mode, verification, proof_ms, portable) = match &proof {
        Some(p) => {
            let ms = proof_start.elapsed().as_secs_f64() * 1000.;
            write(&evidence("selection.lean"), p.script())?;
            (
                emit_proved_assembly(p, opts, record)?,
                "model_equivalence",
                "lean4+machine-model",
                ms,
                p.portable().iter().map(String::as_str).collect::<Vec<_>>(),
            )
        }
        None if graph && verified.variants().is_empty() => (
            laser_emit_c::try_emit_module(verified.module(), opts)?,
            "portable",
            "lean4",
            0.,
            vec![],
        ),
        None => (
            emit_portable_blocks(verified, opts, record)?,
            "portable",
            "lean4",
            0.,
            verified.variants().iter().map(|v| v.function()).collect(),
        ),
    };
    let mut edges = vec![];
    if let Some(list) = settings.pairs {
        if settings.value_calls {
            edges = plan.ok_or("missing --value-calls plan")?.append(
                verified,
                pair_options,
                &mut bundle,
            )?;
        } else {
            laser_emit_c::emit::append_value_results(verified, pair_options, list, &mut bundle)?;
        }
    }
    settings.inline.record(module, &bundle.inline_sites)?;
    for view in settings.views.iter().filter(|v| v.module == module) {
        view.append(prefix, &mut bundle)?;
    }
    let mut boundary = if let Some((_, text)) = storage {
        let b = laser_emit_c::storage::emit(&verified, text, prefix)?;
        bundle.c_source.push_str(&b.c);
        let end = bundle
            .c_header
            .rfind("#endif")
            .ok_or("missing kernel header guard")?;
        bundle.c_header.insert_str(end, &b.header);
        format!(
            r#""storage":{{"source_blake3":"{}","exports":{:?},"verified_by_lean":false,"ownership":"static","host_preconditions":true}},"#,
            blake3_hex(text.as_bytes()),
            b.exports
        )
    } else {
        String::new()
    };
    if let Some(p) = proof.as_ref().filter(|p| !p.regrouped().is_empty()) {
        let names = p
            .regrouped()
            .iter()
            .map(|i| jstr(&p.selections()[*i].function))
            .collect::<Vec<_>>();
        boundary.push_str(&format!(r#""regrouped_proofs":[{}],"#, names.join(",")));
    }
    let file = |ext: &str| stage.out.join(format!("{module}.{ext}"));
    write(&file("c"), &bundle.c_source)?;
    write(&file("h"), &bundle.c_header)?;
    write(&file("rs"), &bundle.rust_ffi)?;
    let grouped = group.is_some_and(|s| s.split(',').any(|m| m == module));
    let object = stage.temp(&format!("{module}.{}", if grouped { "bc" } else { "o" }));
    if grouped {
        cc_driver::compile_group_input_with_policy(&file("c"), &object, settings.no_builtins)?;
    } else {
        cc_driver::compile_staged_object(&file("c"), &object)?;
    }
    let digest = blake3_hex(&fs::read(&object).map_err(io)?);
    let check = Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-name",
            "laser_selection",
            "--crate-type=lib",
            "--emit=metadata",
        ])
        .arg(file("rs"))
        .arg("-o")
        .arg(stage.temp("checked.rmeta"))
        .output()
        .map_err(io)?;
    if !check.status.success() {
        return Err(format!(
            "Rust binding failed: {}",
            String::from_utf8_lossy(&check.stderr)
        ));
    }
    let returns = graph::return_reports(verified, stage)?;
    let artifact = if graph {
        let deps = verified
            .dependencies()
            .iter()
            .map(|(name, hash)| {
                format!(r#"{{"module":{},"interface_blake3":"{hash}"}}"#, jstr(name))
            })
            .collect::<Vec<_>>()
            .join(",");
        let kind = if grouped {
            "bitcode_blake3"
        } else {
            "object_blake3"
        };
        format!(
            r#""{kind}":"{digest}","interface_blake3":"{}","dependencies":[{deps}],"return_proofs":[{returns}]"#,
            verified.interface()
        )
    } else {
        stage.pack(std::slice::from_ref(&object))?;
        let archive = blake3_hex(&fs::read(&stage.archive).map_err(io)?);
        format!(r#""archive_blake3":"{archive}""#)
    };
    let script = proof.as_ref().map_or_else(
        || "null".to_owned(),
        |p| jstr(&blake3_hex(p.script().as_bytes())),
    );
    let reports = proof
        .as_ref()
        .map_or_else(|| "null".to_owned(), |p| jstr(p.reports()));
    let selections = proof.as_ref().map_or(&[][..], |p| p.selections());
    let c = blake3_hex(bundle.c_source.as_bytes());
    if fs::read(witness).map_err(io)? != verified.witness().as_bytes() {
        return Err("portable witness changed during verification".into());
    }
    write(&evidence("portable.lsrw"), verified.witness())?;
    write(&evidence("portable.json"), verified.verdict())?;
    let witness = blake3_hex(verified.witness().as_bytes());
    let verdict = blake3_hex(verified.verdict().as_bytes());
    let functions = selections.iter().map(|f| {
        let words = f.words.iter().map(|word| format!("\"0x{word:08x}\""))
            .collect::<Vec<_>>().join(",");
        if let Some(r) = &f.reverse {
            let count = r.edits.len()+usize::from(r.indexed.is_some());
            let indexed = r.indexed.map(|c|format!(r#""descriptor":"x{}","indexed_column":{c},"indexed_base":"x{}","capacity":"w{}","#,count-1,count+1,count+2)).unwrap_or_default();
            let lanes = f.outputs.iter().map(ToString::to_string).collect::<Vec<_>>();
            return format!(concat!(
                r#"{{"function":{},"kind":"reverse","words":[{}],"count":"x{}","edit":{:?},"row_bytes":32,{}"#,
                r#""state_lanes":{:?},"displaced_sites":{:?},"extent_guard":true,"#,
                r#""evidence":"reverse_call_model","instrumented_fuel":false,"exclusive_edits":"caller_obligation"}}"#),
                jstr(&f.function), words, count, r.edits, indexed, lanes, r.displaced);
        }
        let unit = if f.bytes == 0 {
            String::new()
        } else if f.layout.len()>1 {
            describe_views(&f.layout,&f.registers,Some((&f.guarded_sites,&f.site_inputs)),true)
        } else {
            format!(r#","element_bytes":{},"prefix_elements":{}"#, f.layout[0].unit, f.layout[0].elements())
        };
        let inputs=if f.registers.iter().any(|r| matches!(r,laser_syntax::compact::MachineLocation::Lane(..))){
            let locations=f.registers.iter().map(ToString::to_string).collect::<Vec<_>>();
            format!(r#","input_locations":{locations:?}"#)
        } else {String::new()};
        let outputs=if f.stores.is_some() || f.outputs.iter().any(|p|matches!(p,laser_syntax::compact::MachineLocation::Lane(..))){
            let locations=f.outputs.iter().map(ToString::to_string).collect::<Vec<_>>();
            let stores=f.stores.map(|s|format!(r#","result_base":"x{}","result_stores":{},"write_bytes":{},"store_target":"result","exclusive_result":"caller_obligation""#,s.base,s.count,f.outputs.len()*8)).unwrap_or_default();
            format!(r#""output_locations":{locations:?}{stores}"#)
        }else{
            let regs=f.outputs.iter().map(|p|p.proof_code()).collect::<Vec<_>>();
            format!(r#""output_registers":{regs:?}"#)
        };
        let binding = verified.variants().iter()
            .find(|v| v.function() == f.function && v.arch() == "arm64")
            .and_then(|v| v.binding())
            .map(|(base,map)| format!(r#","instance_of":{},"register_map":{}"#,jstr(base),jstr(map)))
            .unwrap_or_default();
        format!(r#"{{"function":{}{binding},"words":[{words}]{inputs},{outputs},"prefix_bytes":{},"guarded_sites":{:?}{unit}}}"#,
            jstr(&f.function), f.bytes, f.guarded_sites)
    }).collect::<Vec<_>>().join(",");
    let portable_json = portable
        .iter()
        .map(|n| jstr(n))
        .collect::<Vec<_>>()
        .join(",");
    let hints = record.into_iter().collect::<Vec<_>>();
    let report = format!(
        concat!(
            "{{{}\"module\":{},\"verification_mode\":\"{}\",",
            "\"lean_ir\":{{\"approved\":{},\"total\":{}}},\"trusted_inline_record_hints\":{:?},",
            "\"assembly\":{{\"target\":\"arm64\",\"mode\":\"{}\",\"selections\":[{}],\"portable\":[{}]}},",
            "\"caller_verified\":false,\"linked_verified\":false,\"force_all_checks\":{},",
            "\"checks_emitted\":{},\"checks_elided\":{},\"prefix_guards\":{},",
            "\"source_blake3\":\"{}\",\"ir_blake3\":\"{}\",\"witness_blake3\":\"{}\",",
            "\"mask_blake3\":\"{}\",\"displaced_prefix_sites\":{},",
            "\"theorems_blake3\":{},\"c_blake3\":\"{}\",{},",
            "\"portable_obligations\":[{}],\"axiom_report\":{},\"proof_ms\":{:.3},\"elapsed_ms\":{:.3}}}"
        ),
        boundary,
        jstr(module),
        verification,
        mask.approved_sites,
        mask.total_sites,
        hints,
        mode,
        functions,
        portable_json,
        force,
        bundle.checks_emitted,
        bundle.checks_elided,
        selections
            .iter()
            .flat_map(|s| &s.layout)
            .filter(|p| p.bytes > 0)
            .count(),
        source,
        ir,
        witness,
        verdict,
        selections
            .iter()
            .map(|s| s.guarded_sites.len())
            .sum::<usize>(),
        script,
        c,
        artifact,
        obligations(verified, proof.as_ref()),
        reports,
        proof_ms,
        start.elapsed().as_secs_f64() * 1000.
    );
    write(&evidence("selection.json"), &report)?;
    let identity = blake3_hex(format!("{module}:{source}:{ir}:{witness}:{verdict}:{script}:{c}:[{returns}]:[{functions}]:[{portable_json}]").as_bytes());
    let summary = if proof.is_none() {
        format!("Checked portable K for {portable:?}. No assembly selected or proved.")
    } else {
        format!(
            "Checked portable K. Arm64 model results {:?}. Portable alternatives {portable:?}. Inspect the linked caller separately.",
            selections
                .iter()
                .map(|s| s.function.as_str())
                .collect::<Vec<_>>()
        )
    };
    Ok(Unit {
        packets: settings
            .caller
            .and(proof.as_ref())
            .map(|p| caller::Packets::new(module, p)),
        edges,
        report,
        summary,
        object,
        digest,
        selected: selections
            .iter()
            .map(|s| (s.function.clone(), s.words.clone()))
            .collect(),
        identity,
    })
}
