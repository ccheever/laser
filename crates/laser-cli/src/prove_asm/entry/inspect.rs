//! @ref LLP 0049.019.003#revision — query the entire named interval.
//! This command never creates a linkable artifact or selects code.
use super::{Command, blake3_hex, fs, io, is_valid_symbol_prefix, jstr, linked, write};
use crate::native_bundle::Stage;
use laser_pilot::region::entry::inspect::{Effects, Plan, names};
use std::fmt::Write as _;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;
fn certificate(stage: &Path, words: &[u32], effects: &[Effects]) -> Result<Option<String>> {
    let mut proof = format!(
        "{}\ndef words : List Nat := {words:?}\n",
        include_str!("dispatch.lean")
    );
    let mut count = 0;
    for (pc, e) in effects.iter().enumerate() {
        if let Some(d) = &e.dispatch {
            writeln!(
                proof,
                r#"def jump{pc} : Jump := ⟨{}, {}, {}, {pc}, {}, {}, {}, {}, {:?}⟩
theorem checked{pc} : jump{pc}.ok words := by decide +kernel
theorem destinations{pc} (base : Int) (n : Nat) (l : jump{pc}.lo ≤ n) (r : n ≤ jump{pc}.hi) :
  jump{pc}.decode words = true ∧ ∃ t ∈ jump{pc}.targets, t < words.length ∧
  (base + jump{pc}.byte words (zeros n)) % 2^64 = (base + ↑(4 * t : Nat)) % 2^64 :=
  covered checked{pc} base n l r"#,
                d.clz, d.adr, d.add, d.lo, d.hi, d.min, d.max, e.edges
            )
            .unwrap();
            count += 1;
        }
    }
    if count == 0 {
        return Ok(None);
    }
    proof.push_str("#print axioms covered\nend Laser.Dispatch\n");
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
    if report.trim() != "'Laser.Dispatch.covered' depends on axioms: [propext, Quot.sound]" {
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
    while let Some(opt) = options.next() {
        match opt {
            "--json" if !structured => structured = true,
            "--proof-input" if !proof && !json => proof = true,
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
    let (words, effects) = plan.inspect(&m, &stage.0)?;
    let link = image
        .map(|p| linked(&fs::read(p).map_err(io)?, &words, plan.align(), &symbol))
        .transpose()?
        .unwrap_or_else(|| "null".into());
    let replay = certificate(&stage.0, &words, &effects)?;
    if proof {
        return replay.ok_or("no computed dispatch".into());
    }
    let digest = replay
        .map(|s| jstr(&blake3_hex(s.as_bytes())))
        .unwrap_or_else(|| "null".into());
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
        let dispatch = e.dispatch.map_or_else(
            || "null".into(),
            |d| {
                format!(
                    r#"{{"clz":{},"adr":{},"add":{},"lo":{},"hi":{},"min":{},"max":{}}}"#,
                    d.clz, d.adr, d.add, d.lo, d.hi, d.min, d.max
                )
            },
        );
        let line = row.line;
        let iteration = row
            .iteration
            .map_or_else(|| "null".to_string(), |k| k.to_string());
        let edges = e.edges;
        let display = if json {
            format!(
                r#"{{"line":{line},"iteration":{iteration},"instruction":{},"reads":{reads:?},"writes":{writes:?},"memory":{access},"edges":{edges:?},"dispatch":{dispatch}}}"#,
                jstr(&row.text)
            )
        } else {
            format!(
                "{pc:4} {:08x} L{line} iter={iteration} {}  {reads:?} -> {writes:?}  next {edges:?}  memory {access} dispatch {dispatch}",
                words[pc], row.text
            )
        };
        listing.push(display);
    }
    Ok(if json {
        format!(
            concat!(
                r#"{{"mode":"entry_inspection","target":"arm64-apple-darwin","proved":false,"selectable":false,"runtime_binding_verified":false,"#,
                r#""trusted":["llvm-mc","register_flow","input_ranges"],"pending":["access_bounds","termination","equivalence"],"dispatch_conditional_blake3":{},"#,
                r#""symbol":{},"alignment":{},"source_blake3":"{}","machine_blake3":"{}","clobbers":{:?},"written":{:?},"words":{:?},"linked":{},"rows":[{}]}}"#
            ),
            digest,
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
            "{symbol}, {} words, inspection only. Unproved bounds, termination and equivalence.\nLinked {link}\nConditional dispatch proof {digest}\n{}",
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
