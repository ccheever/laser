//! @ref LLP 0049.019.003#revision — query the entire named interval.
//! This command never creates a linkable artifact or selects code.
use super::{Command, blake3_hex, fs, io, is_valid_symbol_prefix, jstr, linked, write};
use crate::native_bundle::Stage;
use laser_pilot::region::entry::inspect::{Addresses, Effects, Index, Plan, Transfer, names};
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

fn certificate(
    stage: &Path,
    words: &[u32],
    effects: &[Effects],
    labels: &[usize],
    refinement: Option<(u32, String)>,
    portable: Option<String>,
) -> Result<Option<String>> {
    let mut proof = format!(
        "{}\ndef words : List Nat := {words:?}\ndef labels : List Nat := {labels:?}\n",
        include_str!("dispatch.lean")
    );
    let mut count = 0;
    let mut axioms = String::new();
    if effects.iter().any(|e| e.needs_scalar_proof) && refinement.is_none() {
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
                "'Laser.Dispatch.incoming{pc}' depends on axioms: [propext]"
            )
            .unwrap();
            writeln!(
                axioms,
                "'Laser.Dispatch.destinations{pc}' depends on axioms: [propext, Quot.sound]"
            )
            .unwrap();
            count += 1;
        }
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
    let path = stage.join("dispatch.lean");
    write(&path, &proof)?;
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
    Ok(Some(proof))
}

fn report(args: &[String], json: bool) -> Result<String> {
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
            "--also-source" => {
                let name = options
                    .next()
                    .filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("expected --also-source function")?;
                if companions.len() >= 8 || companions.contains(&name) {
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
    let spec = fs::read_to_string(file).map_err(io)?;
    let source = fs::read_to_string(body).map_err(io)?;
    let (k, variants) = laser_syntax::compact::lower_selection(&spec)?;
    let m = laser_ir::elaborate_k("inspect", &k, &[], None).0;
    if !variants.is_empty() || m.has_errors() || !m.imported_fns.is_empty() || !m.externs.is_empty()
    {
        return Err(
            "expected a checked standalone K specification without alternate implementations"
                .into(),
        );
    }
    let plan = Plan::parse(&source)?;
    let symbol = format!("_{}{}", prefix.unwrap_or("laser_"), plan.name());
    if !is_valid_symbol_prefix(&symbol) {
        return Err("invalid symbol".into());
    }
    let stage = Stage::create(&std::env::temp_dir())?;
    let (words, effects) = plan.obligations(&m, &stage.0, bits.is_some())?;
    let link = image
        .map(|p| linked(&fs::read(p).map_err(io)?, &words, plan.align(), &symbol))
        .transpose()?
        .unwrap_or_else(|| "null".into());
    let refinement = bits
        .map(|n| super::source::scalar(&m, plan.name()).map(|s| (n, s)))
        .transpose()?;
    let portable = with_source
        .then(|| super::portable::input(&m, &plan, &companions, with_labels))
        .transpose()?;
    let replay = certificate(
        &stage.0,
        &words,
        &effects,
        &plan.labels(),
        refinement,
        portable,
    )?;
    if proof {
        return replay.ok_or("no computed dispatch".into());
    }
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
                format!(
                    r#"{{"root":{},"store":{},"bytes":{},"base":{},"index":{},"scale":{},"uxtw":{},"offset":{},"post":{}}}"#,
                    a.root, a.store, a.bytes,a.base,a.index.map_or_else(||"null".into(),|v|v.to_string()),a.scale,a.uxtw,a.offset,a.post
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
    Ok(if json {
        format!(
            concat!(
                r#"{{"mode":"entry_inspection","target":"arm64-apple-darwin","proved":false,"selectable":false,"runtime_binding_verified":false,"#,
                r#""trusted":["llvm-mc","register_flow","input_ranges","label_layout"],"pending":["access_bounds","termination","equivalence"],"dispatch_conditional_blake3":{},"scalar_model_refinement":{},"#,
                r#""symbol":{},"alignment":{},"source_blake3":"{}","machine_blake3":"{}","clobbers":{:?},"written":{:?},"words":{:?},"linked":{},"rows":[{}]}}"#
            ),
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
            "{symbol}, {} words, inspection only. Unproved bounds, termination and equivalence.\nLinked {link}\nConditional dispatch proof {dispatch}\nScalar model refinement {details}\n{}",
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
