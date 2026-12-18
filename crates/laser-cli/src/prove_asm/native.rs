//! @ref LLP 0049.010.003#revision — physical archive membership is
//! independent of proof, interface and source call identities.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

const FLAGS: &[&str] = &[
    "-x",
    "ir",
    "-O3",
    "-fno-strict-aliasing",
    "-ffp-contract=off",
    "-fno-fast-math",
    "-c",
];

pub(super) fn run(cmd: &mut Command) -> Result<Vec<u8>, String> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    let output = cmd.output().map_err(|e| format!("{name}: {e}"))?;
    if !output.status.success() || !output.stderr.is_empty() {
        return Err(format!(
            "{name} ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output.stdout)
}

fn text(cmd: &mut Command) -> Result<String, String> {
    String::from_utf8(run(cmd)?).map_err(|e| e.to_string())
}

fn tools(join: bool) -> Result<String, String> {
    let mut tools = vec!["clang", "llvm-objdump", "llvm-ar"];
    if join {
        tools.push("llvm-link");
    }
    let mut versions = vec![];
    let mut expected = None;
    for tool in tools {
        let version = text(Command::new(tool).arg("--version"))?;
        let line = version
            .lines()
            .find(|s| s.contains("version "))
            .ok_or_else(|| format!("unknown {tool} version"))?
            .trim();
        let major = line
            .split_once("version ")
            .and_then(|(_, s)| s.split('.').next())
            .and_then(|x| x.parse::<u32>().ok())
            .ok_or("invalid LLVM version")?;
        if expected.replace(major).is_some_and(|n| n != major) {
            return Err(format!(
                "use a matching LLVM toolchain for {tool} and clang"
            ));
        }
        versions.push(format!("{}:{}", jstr(tool), jstr(line)));
    }
    let target = text(Command::new("clang").arg("-dumpmachine"))?;
    Ok(format!(
        r#""tools":{{{}}},"target":{},"c_flags":{}"#,
        versions.join(","),
        jstr(target.trim()),
        jstr(&cc_driver::native_object_flags("-O3"))
    ))
}

fn hash(path: &Path) -> Result<String, String> {
    Ok(blake3_hex(&fs::read(path).map_err(io)?))
}

struct Member {
    path: PathBuf,
    digest: String,
    modules: Vec<String>,
}

impl Member {
    fn name(&self) -> &str {
        self.path.file_name().unwrap().to_str().unwrap()
    }
}

fn join(stage: &Bundle, inputs: Vec<Member>) -> Result<(Member, String), String> {
    let bc = stage.temp("laser.group.bc");
    let path = stage.temp("laser.group.o");
    run(Command::new("llvm-link")
        .args(inputs.iter().map(|m| &m.path))
        .arg("-o")
        .arg(&bc))?;
    let bitcode = hash(&bc)?;
    run(Command::new("clang")
        .args(FLAGS)
        .arg(&bc)
        .arg("-o")
        .arg(&path))?;
    if hash(&bc)? != bitcode {
        return Err("changed joint bitcode".into());
    }
    let mut modules = vec![];
    let mut sources = vec![];
    for input in inputs {
        if hash(&input.path)? != input.digest {
            return Err("changed module bitcode".into());
        }
        sources.push(format!(
            r#"{{"module":{},"bitcode_blake3":"{}"}}"#,
            jstr(&input.modules[0]),
            input.digest
        ));
        modules.extend(input.modules);
    }
    let info = format!(
        r#"{{"inputs":[{}],"linked_bitcode_blake3":"{bitcode}","input_flags":"-emit-llvm -c","ir_flags":{}}}"#,
        sources.join(","),
        jstr(&FLAGS.join(" "))
    );
    Ok((
        Member {
            digest: hash(&path)?,
            path,
            modules,
        },
        info,
    ))
}

pub(super) fn pack_entry(stage: &Bundle, path: PathBuf, digest: String) -> Result<String, String> {
    stage.pack(std::slice::from_ref(&path))?;
    let archive = hash(&stage.archive)?;
    verify_archive(
        stage,
        &[Member {
            path,
            digest,
            modules: vec![],
        }],
    )?;
    Ok(archive)
}

fn verify_archive(stage: &Bundle, members: &[Member]) -> Result<(), String> {
    let list = text(Command::new("llvm-ar").arg("t").arg(&stage.archive))?;
    if !list.lines().eq(members.iter().map(Member::name)) {
        return Err("unexpected native archive membership".into());
    }
    for member in members {
        let data = run(Command::new("llvm-ar")
            .arg("p")
            .arg(&stage.archive)
            .arg(member.name()))?;
        if blake3_hex(&data) != member.digest {
            return Err(format!("archive member {} changed", member.name()));
        }
    }
    Ok(())
}

pub(super) fn pack(
    settings: &Settings<'_>,
    modules: &[BoundModule<'_>],
    paths: Vec<(PathBuf, String)>,
    graph: &str,
    operation: Option<(&str, &[u32])>,
    sites: &[laser_emit_c::emit::ValueSite],
    cycles: &[&[u32]],
    schedule: Option<&laser_emit_c::emit::LoopSchedule>,
) -> Result<(String, Option<image::Evidence>), String> {
    let mut evidence = None;
    let stage = settings.stage;
    if settings.group.is_none()
        && settings.leaves.is_none()
        && settings.pairs.is_none()
        && settings.loop_words.is_none()
        && settings.entries.is_none()
    {
        stage.pack(&paths.into_iter().map(|(path, _)| path).collect::<Vec<_>>())?;
        return Ok((String::new(), None));
    }
    let mut group: BTreeSet<_> = settings
        .group
        .into_iter()
        .flat_map(|s| s.split(','))
        .collect();
    let mut leaves: BTreeSet<_> = settings
        .leaves
        .into_iter()
        .flat_map(|s| s.split(','))
        .collect();
    if let Some(q) = &settings.loop_words {
        leaves.insert(q.caller);
    }
    let mut loop_words = "null".to_owned();
    let mut members = vec![];
    let mut combined = vec![];
    let mut exports = BTreeMap::new();
    for (unit, (path, digest)) in modules.iter().zip(paths) {
        let m = unit.module();
        for f in &m.functions {
            if f.export_abi
                && exports
                    .insert(f.name.clone(), (&m.name, f.is_pub, f.name.as_str()))
                    .is_some()
            {
                return Err(format!("duplicate public symbol {}", f.name));
            }
        }
        let part = Member {
            path,
            digest,
            modules: vec![m.name.clone()],
        };
        if group.remove(m.name.as_str()) {
            combined.push(part)
        } else {
            members.push(part)
        }
    }
    if !group.is_empty() {
        return Err(format!("--codegen-group unknown modules {group:?}"));
    }
    let pairs = settings.pairs.unwrap_or("");
    for item in settings.pairs.into_iter().flat_map(|s| s.split(',')) {
        let (origin, name) = item.split_once('.').ok_or("invalid --value-result")?;
        let Some(&(module, true, source)) = exports.get(name) else {
            return Err(format!("unknown --value-result {item}"));
        };
        if module != origin
            || source != name
            || exports.contains_key(&format!("k_pair_{name}"))
            || exports
                .insert(format!("value_{name}"), (module, true, source))
                .is_some()
        {
            return Err(format!(
                "invalid --value-result {item} or public name collision"
            ));
        }
    }
    // @ref LLP 0049.012.005#revision — width is part of the
    // external symbol. Include the complete bindings in the native ID.
    let mut fixed = Vec::new();
    for view in &settings.views {
        let Some(&(module, true, source)) = exports.get(&format!("value_{}", view.function)) else {
            return Err(format!("missing --fixed-view value entry {}", view.root));
        };
        if module != view.module
            || source != view.function
            || exports
                .insert(view.name.clone(), (module, true, source))
                .is_some()
        {
            return Err(format!("--fixed-view export collision {}", view.name));
        }
        let digest = |ext: &str| hash(&stage.out.join(format!("{module}.{ext}")));
        fixed.push(format!(
            r#"{{"root":{},"words":{},"symbol":{},"abi":"const uint64_t (*)[{}] -> uint64_t","unexpected_error":"trap","assumes":"non-null aligned live immutable initialized array","abi_verified":false,"theorem":"{}.total","header_blake3":"{}","rust_blake3":"{}"}}"#,
            jstr(view.root), view.width, jstr(&format!("{}{}", settings.prefix, view.name)), view.width,
            view.theorem(), digest("h")?, digest("rs")?
        ));
    }
    let extensions = if fixed.is_empty() {
        String::new()
    } else {
        format!(r#""fixed_views":[{}],"#, fixed.join(","))
    };
    let mut versions = tools(!combined.is_empty())?;
    if settings.no_builtins {
        versions.push_str(r#","group_extra_c_flags":["-fno-builtin"]"#);
    }
    let grouping = if combined.is_empty() {
        "null".to_owned()
    } else {
        let (member, info) = join(stage, combined)?;
        members.push(member);
        info
    };
    let mut reports = vec![];
    let mut observed = vec![];
    let mut targets = Vec::new();
    let mut unchecked = Vec::new();
    for member in &members {
        let table = object_leaf::Table::read(&member.path)?;
        for (name, &(module, public, source)) in &exports {
            if !member.modules.contains(module) {
                continue;
            }
            let symbol = format!(
                "{}{}{name}",
                if cfg!(target_os = "macos") { "_" } else { "" },
                settings.prefix
            );
            let qualified = format!("{module}.{name}");
            table.export(&symbol)?;
            if public && let Some(request) = &settings.entries {
                if let Some(&import) = request.calls.get(qualified.as_str()) {
                    let (words, calls) = table
                        .imported(&member.path, &symbol, import)
                        .map_err(|e| format!("--require-linked-call {qualified}: {e}"))?;
                    targets.push(entries::Target {
                        function: qualified,
                        symbol,
                        member: member.name().to_owned(),
                        words,
                        calls,
                    });
                    continue;
                }
                if !leaves.contains(qualified.as_str()) {
                    unchecked.push(qualified.clone());
                }
            }
            if public && leaves.remove(qualified.as_str()) {
                let demanded = operation
                    .filter(|(root, _)| *root == format!("{module}.{source}"))
                    .map(|(_, w)| w);
                let query = settings
                    .loop_words
                    .as_ref()
                    .filter(|q| q.caller == qualified);
                let packets = if query.is_some() { cycles } else { &[] };
                let required = packets.first().copied();
                if required.zip(demanded).is_some_and(|(a, b)| a != b) {
                    return Err("incompatible operation and loop demands".into());
                }
                let report = table
                    .inspect(
                        &member.path,
                        &symbol,
                        required.or(demanded),
                        packets,
                        query.is_some_and(|q| q.inner),
                        query.and(schedule).map(|s| s.width as usize),
                    )
                    .map_err(|e| match query {
                        Some(q) if q.inner || packets.len() > 1 => {
                            format!("--require-loop-words {qualified}={}: {e}", q.provider)
                        }
                        _ => format!("--require-object-leaf {qualified}: {e}"),
                    })?;
                if let Some(q) = query {
                    if let Some((zero, path)) = settings.linked {
                        evidence = Some(image::read(
                            path,
                            zero,
                            &symbol,
                            &report,
                            required.ok_or("missing loop packet")?,
                        )?);
                    }
                    let size = report.component.len();
                    // @ref LLP 0049.016.008#revision — preserve the enclosing
                    // component fields even when only the local loop is bounded.
                    let inner = if q.inner {
                        let n = report.inner.len();
                        let bound = q.limit.ok_or("missing inner loop limit")?;
                        if n == 0 || n > bound {
                            return Err(format!(
                                "--require-loop-words {qualified} inner loop has {n} instructions, exceeds {bound}"
                            ));
                        }
                        format!(
                            r#""inner":{{"instructions":{n},"limit":{bound},"byte_offsets":{:?}}},"#,
                            report.inner
                        )
                    } else {
                        String::new()
                    };
                    let outer = q.limit.filter(|_| !q.inner);
                    if outer.is_some_and(|n| size > n) {
                        return Err(format!(
                            "--require-loop-words {qualified} cycle has {size} instructions, exceeds {}",
                            q.limit.unwrap()
                        ));
                    }
                    let limit = outer.map_or("null".into(), |n| n.to_string());
                    let extra = if let Some(s) = schedule {
                        let tail = report.cleanup.len();
                        if q.limit.is_some_and(|n| tail > n) {
                            return Err(format!(
                                "--require-loop-words {qualified} cleanup has {tail} instructions, exceeds {}",
                                q.limit.unwrap()
                            ));
                        }
                        let kind = if s.width == 1 {
                            "none"
                        } else if report.single {
                            "packet"
                        } else {
                            "cycle"
                        };
                        format!(
                            r#""width":{},"selected_offsets":{:?},"cleanup_kind":"{kind}","cleanup_instructions":{tail},"cleanup_byte_offsets":{:?},"#,
                            s.width, report.starts, report.cleanup
                        )
                    } else if packets.len() > 1 || q.inner {
                        let hits = q
                            .provider
                            .split('+')
                            .zip(&report.starts)
                            .zip(packets)
                            .map(|((p, start), words)| {
                                format!(
                                    r#"{{"provider":{},"byte_offset":{start},"instructions":{}}}"#,
                                    jstr(p),
                                    words.len()
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(",");
                        format!(
                            r#""packets":[{hits}],"placement":"single-entry straight-line loop, static words only, origin unknown","#
                        )
                    } else {
                        String::new()
                    };
                    loop_words = format!(
                        r#"{{"caller":{},"provider":{},"instructions":{size},"limit":{limit},"byte_offsets":{:?},{inner}{extra}"scope":"Structural cycle with a path to return. Bypass and unused results possible. No dataflow, execution, stack or linked guarantee."}}"#,
                        jstr(q.caller),
                        jstr(q.provider),
                        report.component
                    );
                }
                let file = format!("{qualified}.leaf.txt");
                write(&stage.out.join(&file), &report.listing)?;
                observed.push(format!(r#"{{"function":{},"symbol":{},"member":{},"listing":{},"listing_blake3":"{}","instructions":{},"selected_offset":{}}}"#,
                    jstr(&qualified),jstr(&symbol),jstr(member.name()),jstr(&file),blake3_hex(report.listing.as_bytes()),report.count,report.offset.map_or("null".into(),|x|x.to_string())));
                if settings.entries.is_some() {
                    targets.push(entries::Target {
                        function: qualified,
                        symbol,
                        member: member.name().to_owned(),
                        words: report.words,
                        calls: vec![],
                    });
                }
            }
        }
        if hash(&member.path)? != member.digest {
            return Err("object changed during inspection".into());
        }
        reports.push(format!(
            r#"{{"member":{},"modules":{:?},"object_blake3":"{}"}}"#,
            jstr(member.name()),
            member.modules,
            member.digest
        ));
    }
    if !leaves.is_empty() {
        return Err(format!(
            "--require-object-leaf unknown public functions {leaves:?}"
        ));
    }
    stage.pack(&members.iter().map(|m| m.path.clone()).collect::<Vec<_>>())?;
    let archive = hash(&stage.archive)?;
    verify_archive(stage, &members)?;
    if hash(&stage.archive)? != archive {
        return Err("archive changed during inspection".into());
    }
    let routes = sites
        .iter()
        .map(|s| format!("[{}, {}]", jstr(&s.edge[0]), jstr(&s.edge[1])))
        .collect::<Vec<_>>()
        .join(", ");
    let ids = sites
        .iter()
        .map(|s| {
            format!(
                r#"{{"caller":{},"callee":{},"function_id":{},"result_local":{}}}"#,
                jstr(&s.edge[0]),
                jstr(&s.edge[1]),
                s.caller_id,
                s.temporary
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let linked = if let Some(req) = &settings.entries {
        req.check(stage, targets, unchecked)?
    } else {
        String::new()
    };
    let inline = settings.inline.evidence();
    let native = format!(
        r#"{{{versions},{extensions}{linked}{inline}"value_results":"{pairs}","value_edges":[{routes}],"value_sites":[{ids}],"loop_words":{loop_words},"checks_scope":"K source sites before native optimization","leaf_scope":"Object control flow only. Register values, guard dominance and final linkage unverified.","group":{grouping},"members":[{}],"object_leaves":[{}],"archive_blake3":"{archive}"}}"#,
        reports.join(","),
        observed.join(",")
    );
    let digest = blake3_hex(format!("{graph}:{native}").as_bytes());
    Ok((
        format!(r#""native_blake3":"{digest}","native":{native},"#),
        evidence,
    ))
}
