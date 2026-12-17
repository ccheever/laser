//! @ref LLP 0049.009.001#revision — qualify in the graph, prove
//! within a unit, publish only after all the siblings still match.
use super::*;
use std::collections::BTreeSet;

pub(super) fn build(
    settings: &Settings<'_>,
    path: &Path,
    initial: &str,
    lean: &Path,
    portable: bool,
    only: Option<&str>,
) -> Result<(String, String), String> {
    if portable && only.is_some() {
        return Err("--asm-only requires --prove-asm".into());
    }
    let start = Instant::now();
    let stage = settings.stage;
    let modules = BoundModule::check_graph(path, lean, &stage.temp(""), |m, deps| {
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
    })?;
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
            declared.insert(format!("{name}.{}", alt.function()));
        }
    }
    let requested = match only {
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
    let mut actual = BTreeSet::new();
    let mut objects = Vec::new();
    let mut reports = Vec::new();
    let mut identity = format!("{entry}:{}:{}:", settings.prefix, settings.force);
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
            unit,
            &witness,
            None,
            chosen.is_empty(),
            Some(&chosen),
            Instant::now(),
        )
        .map_err(|e| format!("{name}.lsrk: {e}"))?;
        for function in result.selected {
            if !actual.insert(format!("{name}.{function}")) {
                return Err("duplicate machine selection in proof evidence".into());
            }
        }
        objects.push(result.object);
        reports.push(result.report);
        identity.push_str(&result.identity);
    }
    if actual != requested {
        return Err("machine proof evidence differs from requested selections".into());
    }
    stage.pack(&objects)?;
    let graph = blake3_hex(identity.as_bytes());
    let archive = blake3_hex(&fs::read(&stage.archive).map_err(io)?);
    let choices = actual.into_iter().collect::<Vec<_>>();
    let report = format!(
        concat!(
            r#"{{"entry":{},"selected":{:?},"graph_blake3":"{}","archive_blake3":"{}","#,
            r#""caller_verified":false,"linked_verified":false,"modules":[{}],"elapsed_ms":{:.3}}}"#
        ),
        jstr(entry),
        choices,
        graph,
        archive,
        reports.join(","),
        start.elapsed().as_secs_f64() * 1000.
    );
    write(&stage.out.join("selection.json"), &report)?;
    for unit in &modules {
        let file = path.with_file_name(format!("{}.lsrk", unit.module().name));
        if !fs::symlink_metadata(&file).map_err(io)?.is_file()
            || fs::read(&file).map_err(io)? != unit.source().as_bytes()
        {
            return Err(format!("{} changed during machine proof", file.display()));
        }
    }
    let summary = format!(
        "Checked {} K modules. Arm64 model results {choices:?}. Inspect the linked caller separately.",
        modules.len()
    );
    Ok((report, summary))
}
