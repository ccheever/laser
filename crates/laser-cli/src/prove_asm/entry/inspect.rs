//! @ref LLP 0049.019.003#revision — query the entire named interval.
//! This command never creates a linkable artifact or selects code.
use super::{Command, blake3_hex, fs, io, is_valid_symbol_prefix, jstr, write};
use crate::native_bundle::Stage;
use laser_pilot::region::entry::inspect::{
    Addresses, Effects, Index, Inspection, Plan, Transfer, names,
};
use std::fmt::Write as _;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;
// @ref LLP 0049.019.004#revision — serialize only instruction
// positions, typed producer evidence, and the declared label layout.
// Neither the source operands nor disassembly enter the Lean program.
fn operation(step: Transfer, json: bool) -> String {
    match step {
        Transfer::Move(pc) if json => format!(r#"{{"move":{pc}}}"#),
        Transfer::Move(pc) => format!(".move {pc}"),
        Transfer::Choose(pc, left) if json => format!(r#"{{"choose":{pc},"left":{left}}}"#),
        Transfer::Choose(pc, left) => format!(".choose {pc} {left}"),
        Transfer::Add(pc, index, shift) => {
            let term = match index {
                Index::Literal { pc, value } if json => {
                    format!(r#""literal":{pc},"value":{value}"#)
                }
                Index::Literal { pc, value } => format!(".constant {pc} {value}"),
                Index::Mask {
                    pc,
                    source,
                    literal,
                    mask,
                    left,
                } if json => format!(
                    r#""and":{pc},"source":{source},"literal":{literal},"mask":{mask},"left":{left}"#
                ),
                Index::Mask {
                    pc,
                    source,
                    literal,
                    mask,
                    left,
                } => format!(".mask {pc} {source} {literal} {mask} {left}"),
                Index::Zeros { pc, source, lo, hi } if json => {
                    format!(r#""clz":{pc},"source":{source},"lo":{lo},"hi":{hi}"#)
                }
                Index::Zeros { pc, source, lo, hi } => format!(".count {pc} {source} {lo} {hi}"),
            };
            if json {
                let (min, max) = index.bounds();
                format!(r#"{{"add":{pc},"shift":{shift},{term},"min":{min},"max":{max}}}"#)
            } else {
                format!(".add {pc} ({term}) {shift}")
            }
        }
    }
}

fn routes(d: &Addresses, json: bool) -> String {
    let terms = d
        .routes
        .iter()
        .map(|path| {
            let steps = path
                .steps
                .iter()
                .map(|&s| operation(s, json))
                .collect::<Vec<_>>()
                .join(", ");
            if json {
                format!(r#"{{"adr":{},"steps":[{steps}]}}"#, path.adr)
            } else {
                format!("⟨{}, [{steps}]⟩", path.adr)
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{terms}]")
}

// @ref LLP 0049.019.006#one-image — every peer follows the primary
// entry path, including independent assembly and conditional dispatch.
pub(super) struct Checked<'a> {
    pub(super) plan: Plan<'a>,
    pub(super) symbol: String,
    words: Vec<u32>,
    effects: Vec<Effects>,
    scalar_crosschecks: Vec<bool>,
    site: Option<super::Location>,
}

fn inspect<'a>(
    m: &'a laser_ir::IrModule,
    source: &'a str,
    prefix: &str,
    image: Option<&[u8]>,
    refine: bool,
) -> Result<Checked<'a>> {
    let plan = Plan::parse_in(source, Some(m))?;
    let symbol = format!("_{prefix}{}", plan.name());
    if !is_valid_symbol_prefix(&symbol) {
        return Err("invalid symbol".into());
    }
    let stage = Stage::create(&std::env::temp_dir())?;
    let Inspection {
        words,
        effects,
        scalar_crosschecks,
    } = plan.obligations(m, &stage.0, refine)?;
    let site = image
        .map(|bytes| super::locate(bytes, &words, plan.align(), &symbol))
        .transpose()?;
    Ok(Checked {
        plan,
        symbol,
        words,
        effects,
        scalar_crosschecks,
        site,
    })
}

fn joint(
    out: &mut String,
    bytes: &[u8],
    main: &Checked<'_>,
    peers: &[Checked<'_>],
    sources: usize,
    with_labels: bool,
) -> Result<()> {
    out.push_str(include_str!("joint.lean"));
    writeln!(
        out,
        "\ndef imageBlake3 : List Nat := {:?}",
        blake3_hex(bytes).as_bytes()
    )
    .unwrap();
    let mut names = Vec::new();
    for (i, entry) in std::iter::once(main).chain(peers).enumerate() {
        let site = entry.site.as_ref().ok_or("missing linked position")?;
        let (key, data, ns, labels) = if i == 0 {
            (
                "mainEntry".to_string(),
                "primary".to_string(),
                String::new(),
                "machineLabels".to_string(),
            )
        } else {
            let n = i - 1;
            let ns = format!("Peer{n}");
            if with_labels {
                writeln!(
                    out,
                    "namespace {ns}\n{}end {ns}",
                    super::portable::label_data(&entry.plan)?
                )
                .unwrap();
            }
            (
                format!("peer{n}"),
                format!("other{}", sources + n),
                format!("{ns}."),
                format!("{ns}.machineLabels"),
            )
        };
        let hints = if with_labels {
            format!("some {labels}")
        } else {
            "none".to_string()
        };
        let (gpr, simd, flags) = entry.plan.declared_frame();
        writeln!(out,
            "def {key} : LinkedEntry := ⟨{data}, {:?}, {}, {}, {}, Laser.Dispatch.{ns}words, Laser.Dispatch.{ns}labels, {hints}, {gpr:?}, {simd:?}, {flags}⟩",
            entry.symbol.as_bytes(), site.addr, site.start, entry.plan.align()).unwrap();
        names.push(key);
    }
    writeln!(
        out,
        "def linkedEntries : List LinkedEntry := [{}]",
        names.join(", ")
    )
    .unwrap();
    out.push_str("theorem placed : placedEntries linkedEntries = true := by decide +kernel\nend Laser.Portable\n");
    Ok(())
}

fn dispatch(
    proof: &mut String,
    axioms: &mut String,
    entry: &Checked<'_>,
    ns: &str,
    refine: bool,
) -> Result<usize> {
    let Checked {
        words,
        effects,
        plan,
        ..
    } = entry;
    writeln!(
        proof,
        "def words : List Nat := {words:?}\ndef labels : List Nat := {:?}",
        plan.labels()
    )
    .unwrap();
    let mut count = 0;
    if effects.iter().any(|e| e.needs_scalar_proof) && !refine {
        return Err("pending branch needs scalar refinement".into());
    }
    if effects.iter().any(|e| e.dispatch.is_some()) {
        let mut flow = effects
            .iter()
            .map(|e| (Vec::new(), e.writes & 0x3ffff))
            .collect::<Vec<_>>();
        for (pc, e) in effects.iter().enumerate() {
            for &to in &e.edges {
                flow[to].0.push(pc);
            }
        }
        writeln!(proof, "def flow : Flow := {flow:?}").unwrap();
    }
    for (pc, e) in effects.iter().enumerate() {
        if let Some(d) = &e.dispatch {
            writeln!(proof,
                "def jump{pc} : Jump := ⟨{pc}, {:?}, {}⟩\ntheorem incoming{pc} : jump{pc}.inputs flow words = true := by decide +kernel\ntheorem checked{pc} : jump{pc}.ok words labels = true := by decide +kernel\ntheorem destinations{pc} : jump{pc}.inputs flow words = true ∧ jump{pc}.Covered words labels := ⟨incoming{pc}, covered checked{pc}⟩",
                e.edges, routes(d,false)).unwrap();
            writeln!(
                proof,
                "#print axioms incoming{pc}\n#print axioms destinations{pc}"
            )
            .unwrap();
            writeln!(
                axioms,
                "'Laser.Dispatch.{ns}incoming{pc}' depends on axioms: [propext]"
            )
            .unwrap();
            writeln!(
                axioms,
                "'Laser.Dispatch.{ns}destinations{pc}' depends on axioms: [propext, Quot.sound]"
            )
            .unwrap();
            count += 1;
        }
    }
    Ok(count)
}

fn certificate(
    stage: &Path,
    main: &Checked<'_>,
    peers: &[Checked<'_>],
    refinement: Option<(u32, String)>,
    portable: Option<String>,
) -> Result<Option<String>> {
    let Checked { words, effects, .. } = main;
    let mut proof = format!("{}\n", include_str!("dispatch.lean"));
    let mut axioms = String::new();
    let mut count = dispatch(&mut proof, &mut axioms, main, "", refinement.is_some())?;
    for (i, peer) in peers.iter().enumerate() {
        writeln!(proof, "namespace Peer{i}").unwrap();
        count += dispatch(&mut proof, &mut axioms, peer, &format!("Peer{i}."), false)?;
        writeln!(proof, "end Peer{i}").unwrap();
    }
    if count == 0 && refinement.is_none() && portable.is_none() {
        return Ok(None);
    }
    proof.push_str("#print axioms covered\nend Laser.Dispatch\n");
    axioms.push_str("'Laser.Dispatch.covered' depends on axioms: [propext, Quot.sound]");
    if let Some((n, program)) = refinement {
        if words.len() > 64
            || effects
                .iter()
                .enumerate()
                .any(|(pc, e)| e.edges.iter().any(|&t| t <= pc))
        {
            return Err("scalar refinement requires at most 64 words and forward edges".into());
        }
        let branches = effects
            .iter()
            .enumerate()
            .filter(|(_, e)| e.needs_scalar_proof)
            .map(|(pc, e)| (pc, &e.edges))
            .collect::<Vec<_>>();
        proof.push_str(include_str!("model.lean"));
        writeln!(
            proof,
            "\n{program}def branches : List (Nat × List Nat) := {branches:?}\ndef mask : Nat := {}",
            (1 << n) - 1
        )
        .unwrap();
        proof.push_str(include_str!("refine.lean"));
        axioms.push_str("\n'Laser.Entry.Block.refinement' depends on axioms: [propext, Classical.choice, Quot.sound]");
    }
    if let Some(source) = portable {
        proof.push_str(&source);
    }
    check_text(stage, &proof, &axioms)?;
    Ok(Some(proof))
}

fn check_text(stage: &Path, proof: &str, axioms: &str) -> Result<()> {
    let path = stage.join("dispatch.lean");
    write(&path, proof)?;
    let mut cmd = Command::new("lean");
    cmd.current_dir(stage)
        .env(
            "ELAN_TOOLCHAIN",
            include_str!("../../../../../lean/LaserCheck/lean-toolchain").trim(),
        )
        .args(["-j2", "-M", "2048", "-DwarningAsError=true", "--stdin"])
        .stdin(fs::File::open(&path).map_err(io)?);
    let report =
        laser_verify::lean_mask::bounded_replay(&mut cmd, &stage.join("report"), 65536, 45)?;
    if report.trim() != axioms {
        return Err(format!("unexpected dispatch proof output: {report}"));
    }
    Ok(())
}

// @ref LLP 0050.001.008#bind-a-parameter-to-its-physical-field
// Keep the full record identity even when two layouts and their machine
// words have the same size. No proof or execution rights come from this.
fn placements(plan: &Plan, scalar_crosschecks: &[bool], json: bool) -> Result<String> {
    let mut rows = vec![];
    for p in plan.placements() {
        let r = p.record;
        let mut fields = vec![];
        for f in &r.fields {
            let laser_ir::Ty::Scalar(s) = f.ty else {
                return Err("expected scalar field".into());
            };
            use laser_ir::ScalarTy::*;
            let kind = match s {
                U8 => "u8",
                U32 => "u32",
                U64 => "u64",
                I32 => "i32",
                I64 => "i64",
                Bool => "bool",
                F32 => "f32",
                F64 => "f64",
                Unit | Usize(_) => return Err("expected a fixed-width field".into()),
            };
            fields.push(if json {
                format!(
                    r#"{{"name":{},"type":{},"offset":{},"size":{},"align":{}}}"#,
                    jstr(&f.name),
                    jstr(kind),
                    f.offset,
                    f.size,
                    f.align
                )
            } else {
                format!("{} {kind} at {}", f.name, f.offset)
            });
        }
        rows.push(if json {
            format!(concat!(
                r#"{{"parameter":{},"index":{},"root":{},"count":{},"edit":{},"record":{},"field":{},"#,
                r#""size":{},"align":{},"fields":[{}]}}"#),
                jstr(p.parameter),p.index,p.root,p.root+1,p.edit,jstr(&r.name),jstr(&p.field.name),
                r.size,r.align,fields.join(","))
        } else {
            format!("Place {}={}.{} (x{},w{} records, size {} align {}, {}). Unproved placement.\n",
                p.parameter,r.name,p.field.name,p.root,p.root+1,r.size,r.align,fields.join(", "))
        });
    }
    Ok(if json && !rows.is_empty() {
        let choices = plan
            .choices()
            .iter()
            .map(|(line, taken)| format!(r#"{{"line":{line},"taken":{taken}}}"#))
            .collect::<Vec<_>>();
        format!(
            r#""placements":[{}],"layout_choices":[{}],"layout_variants_checked":{},"layout_scalar_crosschecks":{:?},"#,
            rows.join(","),
            choices.join(","),
            scalar_crosschecks.len(),
            scalar_crosschecks
        )
    } else {
        if !rows.is_empty() {
            rows.push(format!(
                "Whole scalar encoder ran on {} of {} expansions.\n",
                scalar_crosschecks.iter().filter(|&&ok| ok).count(),
                scalar_crosschecks.len()
            ));
        }
        for (line, taken) in plan.choices() {
            rows.push(format!("Layout choice on line {line} is {taken}.\n"));
        }
        rows.join("")
    })
}

fn standalone(file: &str) -> Result<(String, laser_ir::IrModule)> {
    let spec = fs::read_to_string(file).map_err(io)?;
    let (k, variants) = laser_syntax::compact::lower_selection(&spec)?;
    let m = laser_ir::elaborate_k("inspect", &k, &[], None).0;
    if !variants.is_empty() || m.has_errors() || !m.imported_fns.is_empty() || !m.externs.is_empty()
    {
        return Err(
            "expected a checked standalone K specification without alternate implementations"
                .into(),
        );
    }
    Ok((spec, m))
}

mod graph;

fn report(args: &[String], json: bool) -> Result<String> {
    if let [file, flag, root, providers, leaves, rest @ ..] = args
        && flag == "--compose"
        && providers == "--providers"
        && json
    {
        return graph::report(file, root, leaves, rest);
    }
    // @ref LLP 0049.017.011#checking-the-k-caller
    // Return a module fragment so a client can reuse compiled semantics.
    if let [file, flag, root, providers, leaves, proof] = args
        && flag == "--compose"
        && providers == "--providers"
        && proof == "--proof-input"
        && !json
        && file.ends_with(".lsrk")
        && !file.starts_with('-')
    {
        let (source, m) = standalone(file)?;
        let graph = super::portable::program(&m, root, leaves)?;
        let stage = Stage::create(&std::env::temp_dir())?;
        let library = concat!(
            include_str!("portable.lean"),
            "\n",
            include_str!("compose.lean")
        );
        let data = format!(
            "-- source BLAKE3 {}\n-- semantics BLAKE3 {}\n{graph}",
            blake3_hex(source.as_bytes()),
            blake3_hex(library.as_bytes())
        );
        check_text(&stage.0, &format!("{library}\n{data}"), "")?;
        return Ok(data);
    }
    let [file, body, options @ ..] = args else {
        return Err("expected program.lsrk procedure.lsrm".into());
    };
    if !file.ends_with(".lsrk")
        || !body.ends_with(".lsrm")
        || file.starts_with('-')
        || body.starts_with('-')
    {
        return Err("expected .lsrk and .lsrm paths".into());
    }
    let mut options = options.iter().map(String::as_str);
    let (mut prefix, mut image, mut proof, mut structured) = (None, None, false, false);
    let mut bits = None;
    let mut with_source = false;
    let mut with_labels = false;
    let mut companions = Vec::new();
    let mut caller = None;
    let mut paths = Vec::new();
    while let Some(opt) = options.next() {
        match opt {
            "--json" if !structured => structured = true,
            "--refine-bits" if bits.is_none() => {
                bits = Some(
                    options
                        .next()
                        .and_then(|s| s.parse::<u32>().ok())
                        .filter(|n| (1..=8).contains(n))
                        .ok_or("expected --refine-bits 1..8")?,
                );
            }
            "--proof-input" if !proof && !json => proof = true,
            "--with-source" if !with_source => with_source = true,
            "--with-labels" if !with_labels => with_labels = true,
            "--with-caller" if caller.is_none() => {
                caller = Some(
                    options
                        .next()
                        .filter(|s| s.ends_with(".lsrm") && !s.starts_with('-'))
                        .ok_or("expected --with-caller procedure.lsrm")?,
                );
            }
            "--also-entry" => {
                let path = options
                    .next()
                    .filter(|s| s.ends_with(".lsrm") && !s.starts_with('-'))
                    .ok_or("expected --also-entry procedure.lsrm")?;
                if companions.len() + paths.len() >= 8 || paths.contains(&path) {
                    return Err("expected up to 8 distinct companions".into());
                }
                paths.push(path);
            }
            "--also-source" => {
                let name = options
                    .next()
                    .filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("expected --also-source function")?;
                if companions.len() + paths.len() >= 8 || companions.contains(&name) {
                    return Err("expected up to 8 distinct companion sources".into());
                }
                companions.push(name);
            }
            "--symbol-prefix" if prefix.is_none() => {
                prefix = Some(
                    options
                        .next()
                        .filter(|s| is_valid_symbol_prefix(s))
                        .ok_or("expected symbol prefix")?,
                )
            }
            "--require-linked-entries" if image.is_none() => {
                image = Some(
                    options
                        .next()
                        .filter(|s| !s.starts_with('-'))
                        .ok_or("expected image")?,
                )
            }
            _ => return Err(format!("invalid or duplicate query entry option {opt}")),
        }
    }
    if caller.is_some() && (!with_source || image.is_none()) {
        return Err("--with-caller requires --with-source and --require-linked-entries".into());
    }
    if !paths.is_empty() && (!with_source || image.is_none()) {
        return Err("--also-entry requires --with-source and --require-linked-entries".into());
    }
    if !companions.is_empty() && !with_source {
        return Err("--also-source requires --with-source".into());
    }
    if with_labels && !with_source {
        return Err("--with-labels requires --with-source".into());
    }
    if with_source && !proof {
        return Err("--with-source requires --proof-input".into());
    }
    if structured != json {
        return Err("expected --json as a separate flag".into());
    }
    let (spec, m) = standalone(file)?;
    let source = fs::read_to_string(body).map_err(io)?;
    let bytes = image.map(fs::read).transpose().map_err(io)?;
    let prefix = prefix.unwrap_or("laser_");
    let main = inspect(&m, &source, prefix, bytes.as_deref(), bits.is_some())?;
    let texts = paths
        .into_iter()
        .map(fs::read_to_string)
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(io)?;
    let peers = texts
        .iter()
        .map(|s| inspect(&m, s, prefix, bytes.as_deref(), false))
        .collect::<Result<Vec<_>>>()?;
    if (proof || bits.is_some())
        && std::iter::once(&main).chain(&peers).any(|e| e.plan.registers().is_some())
    {
        return Err("private registers require separate physical proof".into());
    }
    if (proof || bits.is_some())
        && std::iter::once(&main)
            .chain(&peers)
            .any(|e| !e.plan.placements().is_empty())
    {
        return Err(
            "record placement requires a separate physical proof, use entry inspection".into(),
        );
    }
    let sources = companions.len();
    for p in &peers {
        if companions.contains(&p.plan.name()) {
            return Err("duplicate companion function".into());
        }
        companions.push(p.plan.name());
    }
    let refinement = bits
        .map(|n| super::source::scalar(&m, main.plan.name()).map(|s| (n, s)))
        .transpose()?;
    let mut portable = with_source
        .then(|| super::portable::input(&m, &main.plan, &companions, with_labels))
        .transpose()?;
    if !peers.is_empty() || caller.is_some() {
        joint(
            portable.as_mut().ok_or("missing source")?,
            bytes.as_deref().ok_or("missing image")?,
            &main,
            &peers,
            sources,
            with_labels,
        )?;
    }
    if let Some(path) = caller {
        super::caller::append(
            portable.as_mut().ok_or("missing source")?,
            path,
            bytes.as_deref().ok_or("missing image")?,
            prefix,
            &main,
            &peers,
        )?;
    }
    let stage = Stage::create(&std::env::temp_dir())?;
    let replay = certificate(&stage.0, &main, &peers, refinement, portable)?;
    if proof {
        return replay.ok_or("no computed dispatch".into());
    }
    let Checked {
        plan,
        symbol,
        words,
        effects,
        scalar_crosschecks,
        site,
    } = main;
    let link = site
        .zip(bytes)
        .map(|(site, bytes)| site.json(&bytes))
        .unwrap_or_else(|| "null".into());
    let digest = replay
        .map(|s| jstr(&blake3_hex(s.as_bytes())))
        .unwrap_or_else(|| "null".into());
    let details = bits.map_or_else(
        || "null".into(),
        |n| format!(r#"{{"low_bits":{n},"all_u32_inputs":true,"proof_blake3":{digest}}}"#),
    );
    let dispatch = if effects.iter().any(|e| e.dispatch.is_some()) {
        digest.as_str()
    } else {
        "null"
    };
    let observed = names(effects.iter().fold(0, |bits, e| bits | e.writes));
    let mut listing = Vec::new();
    for (pc, (row, e)) in plan.rows().iter().zip(effects).enumerate() {
        let reads = names(e.reads);
        let writes = names(e.writes);
        let access = e.access.map_or_else(
            || "null".into(),
            |a| {
                let extra = if a.alignment_slack == 0 {String::new()} else {
                    format!(r#","unproved_alignment_slack_bytes":{}"#,a.alignment_slack)
                };
                format!(
                    r#"{{"root":{},"store":{},"bytes":{},"base":{},"index":{},"scale":{},"uxtw":{},"offset":{},"post":{},"access_offset":{},"writeback_bytes":{}{extra}}}"#,
                    a.root, a.store, a.bytes,a.base,a.index.map_or_else(||"null".into(),|v|v.to_string()),a.scale,a.uxtw,a.offset,a.post,if a.post {0}else{a.offset},if a.post {a.offset}else{0}
                )
            },
        );
        let dispatch = if e.needs_scalar_proof {
            r#"{"checked_by":"scalar_model_refinement"}"#.to_string()
        } else {
            e.dispatch.map_or_else(
                || "null".into(),
                |d| format!(r#"{{"routes":{}}}"#, routes(&d, true)),
            )
        };
        let line = row.line;
        let iteration = row
            .iteration
            .map_or_else(|| "null".to_string(), |k| k.to_string());
        // @ref LLP 0049.019.005#revision — source origins remain
        // display information. They do not enter the linked word proof.
        let mut origin = String::new();
        if !row.inline.is_empty() {
            if json {
                let sites = row
                    .inline
                    .iter()
                    .map(|(name, call, def)| {
                        format!(
                            r#"{{"name":{},"call":{call},"definition":{def}}}"#,
                            jstr(name)
                        )
                    })
                    .collect::<Vec<_>>();
                origin = format!(r#""inline":[{}],"#, sites.join(","));
            } else {
                for (name, call, def) in &row.inline {
                    origin.push_str(&format!("{name}@{call}(def {def}) "));
                }
            }
        }
        let links = plan
            .connections(pc)
            .map(|c| {
                if json {
                    format!(
                        concat!(
                            r#"{{"name":{},"argument":{},"register":{},"output":{},"#,
                            r#""producer_call":{},"producer_exit":{}{}}}"#
                        ),
                        jstr(c.name),
                        jstr(c.parameter),
                        jstr(c.register),
                        jstr(c.field),
                        c.call,
                        c.producer,
                        if c.reusable {
                            r#","reusable":true"#
                        } else {
                            ""
                        }
                    )
                } else {
                    format!(
                        "{}={}({}) from {}.{}@{}{}",
                        c.parameter,
                        c.name,
                        c.register,
                        c.call,
                        c.field,
                        c.producer,
                        if c.reusable { " reusable" } else { "" }
                    )
                }
            })
            .collect::<Vec<_>>();
        if !links.is_empty() {
            if json {
                origin.push_str(&format!(r#""connections":[{}],"#, links.join(",")))
            } else {
                origin.push_str(&format!("{} ", links.join(" ")))
            }
        }
        let edges = e.edges;
        let display = if json {
            format!(
                r#"{{"line":{line},"iteration":{iteration},{origin}"instruction":{},"reads":{reads:?},"writes":{writes:?},"memory":{access},"edges":{edges:?},"dispatch":{dispatch}}}"#,
                jstr(&row.text)
            )
        } else {
            format!(
                "{pc:4} {:08x} L{line} iter={iteration} {origin} {}  {reads:?} -> {writes:?}  next {edges:?}  memory {access} dispatch {dispatch}",
                words[pc], row.text
            )
        };
        listing.push(display);
    }
    let placed = placements(&plan, &scalar_crosschecks, json)?;
    let (placed, pending) = if let Some(registers) = plan.registers() {
        let report = if json {
            format!(r#"{placed}"private_registers":{},"#, jstr(registers))
        } else {
            format!("{placed}Private registers {registers}. Caller binding and absence of veneers unproved.\n")
        };
        (report, r#","caller_binding","no_veneer""#)
    } else if placed.is_empty() {
        (placed, "")
    } else {
        (placed, r#","physical_placement""#)
    };
    Ok(if json {
        format!(
            concat!(
                r#"{{{}"mode":"entry_inspection","target":"arm64-apple-darwin","proved":false,"selectable":false,"runtime_binding_verified":false,"#,
                r#""trusted":["llvm-mc","register_flow","input_ranges","label_layout"],"pending":["access_bounds","termination","equivalence"{}],"dispatch_conditional_blake3":{},"scalar_model_refinement":{},"#,
                r#""symbol":{},"alignment":{},"source_blake3":"{}","machine_blake3":"{}","clobbers":{:?},"written":{:?},"words":{:?},"linked":{},"rows":[{}]}}"#
            ),
            placed,
            pending,
            dispatch,
            details,
            jstr(&symbol),
            plan.align(),
            blake3_hex(spec.as_bytes()),
            blake3_hex(source.as_bytes()),
            plan.declared(),
            observed,
            words,
            link,
            listing.join(",")
        )
    } else {
        format!(
            "{placed}{symbol}, {} words, inspection only. Unproved bounds, termination and equivalence.\nLinked {link}\nConditional dispatch proof {dispatch}\nScalar model refinement {details}\n{}",
            words.len(),
            listing.join("\n")
        )
    })
}

pub(crate) fn query(args: &[String], json: bool) -> i32 {
    match report(args, json) {
        Ok(s) => {
            println!("{s}");
            0
        }
        Err(e) => {
            eprintln!("query entry: {e}");
            1
        }
    }
}
