//! @ref LLP 0049.019.001#evidence — one authored Darwin Arm64 definition.
//! Keep the checked source, operands, object, library and selected image
//! distinct. The Lean model never consults the assembler's disassembly.
use super::{image, native, object_leaf};
use crate::{
    jstr,
    native_bundle::{Bundle, io, write},
};
use laser_emit_c::{EmitOptions, is_valid_symbol_prefix, try_emit_module};
use laser_pilot::region::entry::Entry;
use laser_sunfish::blake3_hex;
use laser_verify::BoundModule;
use std::{fs, path::Path, process::Command};
mod caller;
mod inspect;
mod portable;
mod source;
pub(crate) use inspect::query;

// @ref LLP 0049.017.013.003#revision-before-the-trial
// Demand this report from the instruction count, independently of
// the generator. Omitting the extra decision must fail selection.
fn expected_claims(words: usize) -> String {
    let budget = if words > 256 {
        "'Laser.Entry.fragmentBudget' depends on axioms: [propext]\n"
    } else {
        ""
    };
    let axioms = "depends on axioms: [propext, Classical.choice, Quot.sound]";
    format!("{budget}'Laser.Entry.projection' {axioms}\n'Laser.Entry.equivalent' {axioms}")
}

#[test]
fn long_entry_requires_budget_claim() {
    let ordinary = expected_claims(256);
    assert_ne!(ordinary, expected_claims(257));
    assert_eq!(expected_claims(1024), expected_claims(257));
}

fn replay(stage: &Bundle, proof: &str, words: usize) -> Result<(), String> {
    const PIN: &str = include_str!("../../../../lean/LaserCheck/lean-toolchain");
    let path = stage.out.join("selection.lean");
    write(&path, proof)?;
    let mut cmd = Command::new("lean");
    cmd.current_dir(&stage.out)
        .env("ELAN_TOOLCHAIN", PIN.trim())
        .args(["-j2", "-M", "2048", "-DwarningAsError=true", "--stdin"])
        .stdin(fs::File::open(&path).map_err(io)?);
    let report = laser_verify::lean_mask::bounded_replay(
        &mut cmd, &stage.temp("report"), 65536, 45,
    ).map_err(|e|format!("machine entry rejected (operands, defined registers, clobbers, guards, effects, result or status): {e}"))?;
    let expected = expected_claims(words);
    if report.trim() != expected || fs::read(&path).map_err(io)? != proof.as_bytes() {
        return Err("unexpected entry proof or axioms".into());
    }
    Ok(())
}

fn object(
    stage: &Bundle,
    entry: &Entry,
    symbol: &str,
    procedures: Option<&[laser_pilot::region::entry::local::Procedure]>,
) -> Result<String, String> {
    // Numeric directives are generated only from typed instruction words.
    let mut asm = format!(
        ".text\n.globl {symbol}\n.p2align {}\n{symbol}:\n",
        entry.align.trailing_zeros()
    );
    for w in &entry.words {
        asm.push_str(&format!("\t.long 0x{w:08x}\n"));
    }
    let file = stage.temp("entry.s");
    write(&file, &asm)?;
    let obj = stage.temp("entry.o");
    native::run(
        Command::new("clang")
            .args(["-arch", "arm64", "-c"])
            .arg(&file)
            .arg("-o")
            .arg(&obj),
    )?;
    let digest = blake3_hex(&fs::read(&obj).map_err(io)?);
    let table = object_leaf::Table::read(&obj)?;
    let (listing, words) = if let Some(procs) = procedures {
        let starts = procs.iter().map(|p| p.pc).collect::<Vec<_>>();
        table.local_calls(&obj, symbol, &starts)?
    } else {
        let report = table.inspect(&obj, symbol, None, &[], false, None)?;
        (report.listing, report.words)
    };
    if words != entry.words
        || table.export(symbol)?.start != 0
        || blake3_hex(&fs::read(&obj).map_err(io)?) != digest
    {
        return Err("object differs from the requested public procedure".into());
    }
    write(&stage.out.join("object.txt"), &listing)?;
    Ok(digest)
}

// @ref LLP 0049.019.006#one-image — keep typed positions for a joint replay.
struct Location {
    addr: u64,
    start: usize,
}

impl Location {
    fn json(&self, bytes: &[u8]) -> String {
        format!(
            r#"{{"image_blake3":"{}","address":"0x{:x}","file_offset":{}}}"#,
            blake3_hex(bytes),
            self.addr,
            self.start
        )
    }
}

fn locate(bytes: &[u8], words: &[u32], align: u32, symbol: &str) -> Result<Location, String> {
    let (addr, start) = image::symbols(bytes)
        .and_then(|s| s.entry(symbol, words.len() * 4))
        .ok_or_else(|| format!("expected one Darwin Arm64 executable entry for {symbol}"))?;
    if addr % u64::from(align) != 0 {
        return Err(format!("linked {symbol} misses {} byte alignment", align));
    }
    for (i, w) in words.iter().enumerate() {
        let pos = start + 4 * i;
        if bytes.get(pos..pos + 4) != Some(w.to_le_bytes().as_slice()) {
            return Err(format!("linked {symbol} differs at word {i}"));
        }
    }
    Ok(Location { addr, start })
}

fn linked(bytes: &[u8], words: &[u32], align: u32, symbol: &str) -> Result<String, String> {
    Ok(locate(bytes, words, align, symbol)?.json(bytes))
}

pub(super) fn build(
    stage: &Bundle,
    v: &BoundModule<'_>,
    path: &Path,
    prefix: &str,
    image: Option<&Path>,
    permission: Option<&str>,
    values: bool,
    json: bool,
) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(io)?;
    let m = v.module();
    // @ref LLP 0049.017.013.004#the-visit-contract
    use laser_pilot::region::entry::local;
    // @ref LLP 0049.017.013.005#revision-for-selection
    let (entry, procedures, group) = if values || local::requested(&text) {
        let (entry, procedures, width) = local::parse_selection(&text, values)?;
        (entry, Some(procedures), width)
    } else {
        (Entry::parse_for_export(&text, m)?, None, None)
    };
    // @ref LLP 0049.017.012.002#revision-for-range-selection
    let requested = entry
        .commute
        .as_ref()
        .map(|(name, n)| format!("{name}:{n}"));
    if permission != requested.as_deref() {
        return Err("commute declaration and --commute-edits VIEW:N must agree".into());
    }
    if requested.is_some() && entry.iterations.is_empty() {
        return Err("commute requires a counted edit".into());
    }
    let program = match &procedures {
        Some(procs) => source::local::program(
            v,
            &entry,
            procs,
            values,
            group.as_ref().map(|g| g.widths.as_slice()),
        )?,
        None => source::program(v, &entry)?,
    };
    let name = &entry.name;
    // @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
    // A caller built against the exact ABI must not silently resolve
    // an implementation selected with weaker observation requirements.
    // @ref LLP 0049.017.013.005#revision-for-selection
    // Reserve a namespace on the complete symbol: neither a custom
    // strict prefix nor the prefix/name boundary may recreate it.
    // @ref LLP 0049.017.013.006#review-revision — representable end cursors.
    const GROUP_SCOPE: &str = "laser_k_groups__";
    const VALUE_SCOPE: &str = "laser_k_values__";
    let scoped;
    let prefix = if values {
        if !is_valid_symbol_prefix(prefix) {
            return Err("invalid entry symbol prefix".into());
        }
        let scope = if group.is_some() {
            GROUP_SCOPE
        } else {
            VALUE_SCOPE
        };
        scoped = format!("{scope}{prefix}");
        scoped.as_str()
    } else if let Some((view, number)) = &entry.commute {
        if !is_valid_symbol_prefix(prefix) {
            return Err("invalid entry symbol prefix".into());
        }
        scoped = format!("{prefix}commute{number}_{view}_");
        scoped.as_str()
    } else {
        prefix
    };
    let symbol = format!("_{prefix}{name}");
    if group.is_none() && symbol[1..].starts_with(GROUP_SCOPE) {
        return Err("reserved group observation namespace".into());
    }
    if !values && symbol[1..].starts_with(VALUE_SCOPE) {
        return Err("reserved value observation namespace".into());
    }
    if !is_valid_symbol_prefix(prefix) || !is_valid_symbol_prefix(&symbol) {
        return Err("invalid entry symbol".into());
    }
    let image_data = image.map(|p| fs::read(p).map_err(io)).transpose()?;
    let link = image_data
        .as_deref()
        .map(|bytes| linked(bytes, &entry.words, entry.align, &symbol))
        .transpose()?
        .unwrap_or_else(|| "null".into());
    // @ref LLP 0049.017.012.000#width-and-reachability — the two
    // replays share the width and ordering laws. Acyclic procedures
    // continue using the original control-splitting decision rule.
    let multi = source::uses_ranges(m, &entry);
    let (model, kind, common, check) = if !entry.iterations.is_empty() {
        let model = if group.is_some() {
            "grouped-u32-values"
        } else if values {
            "paired-u32-values"
        } else if procedures.is_some() {
            "local-call-u32-trace"
        } else if requested.is_some() {
            "commuting-u32-trace"
        } else if multi {
            "ranges-u32-trace"
        } else {
            "counted-u32-trace"
        };
        (
            model,
            if group.is_some() {
                "Batch.Item"
            } else if procedures.is_some() {
                "Local.Op"
            } else {
                "Code"
            },
            concat!(
                include_str!("entry/order.lean"),
                "\n",
                include_str!("entry/trip.lean"),
                include_str!("entry/induct.lean"),
                include_str!("entry/sum.lean"),
                include_str!("entry/cursor.lean"),
                include_str!("entry/choice.lean"),
                include_str!("entry/facts.lean"),
                include_str!("entry/quad.lean"),
                include_str!("entry/codeindex.lean"),
                include_str!("entry/iterate.lean"),
                include_str!("entry/group.lean")
            ),
            if group.is_some() {
                include_str!("entry/groupcheck.lean.in")
            } else if values {
                include_str!("entry/valuecheck.lean.in")
            } else if procedures.is_some() {
                include_str!("entry/localcheck.lean.in")
            } else if requested.is_some() {
                concat!(
                    include_str!("entry/rangecheck.lean.in"),
                    include_str!("entry/commuted.lean.in")
                )
            } else if multi {
                concat!(
                    include_str!("entry/rangecheck.lean.in"),
                    include_str!("entry/rangeorder.lean.in")
                )
            } else if entry.uses_blocks() {
                concat!(
                    include_str!("entry/blocks.lean"),
                    include_str!("entry/blockcheck.lean.in")
                )
            } else {
                include_str!("entry/loopcheck.lean.in")
            },
        )
    } else {
        (
            "ordered-u32-trace",
            "Instr",
            "",
            concat!(
                include_str!("entry/order.lean"),
                "\n",
                include_str!("entry/check.lean.in")
            ),
        )
    };
    let prelude = if group.is_some() {
        "import Lean.Elab.Tactic.Basic\nimport Lean.Meta.Closure\nimport Lean.Meta.Tactic.Rewrite\nimport Lean.Meta.Tactic.Replace\n"
    } else if !entry.iterations.is_empty() {
        "import Lean.Elab.Tactic.Basic\n"
    } else {
        ""
    };
    let ranges = if procedures.is_some() {
        concat!(
            include_str!("entry/visit.lean"),
            include_str!("entry/predicate.lean"),
            include_str!("entry/local.lean"),
            include_str!("entry/leaf.lean")
        )
    } else if multi {
        concat!(
            include_str!("entry/blocks.lean"),
            include_str!("entry/ranges.lean"),
            include_str!("entry/passes.lean")
        )
    } else {
        ""
    };
    let exchange = if group.is_some() {
        concat!(
            include_str!("entry/value.lean"),
            include_str!("entry/batch.lean"),
            include_str!("entry/phase.lean"),
            include_str!("entry/fork.lean"),
            include_str!("entry/network.lean"),
            include_str!("entry/access.lean"),
            include_str!("entry/counts.lean"),
            include_str!("entry/bits.lean"),
            include_str!("entry/cursors.lean"),
            include_str!("entry/groupbudget.lean"),
            include_str!("entry/groupwalk.lean")
        )
    } else if values {
        include_str!("entry/value.lean")
    } else if requested.is_some() {
        include_str!("entry/commute.lean")
    } else {
        ""
    };
    // @ref LLP 0049.017.013.003#revision-before-the-trial
    // Charge even shared paths in a second walk over the decoder.
    let mut work = String::new();
    let mut stats = String::new();
    if group.is_some() {
        work.push_str(include_str!("entry/groupmeter.lean.in"));
        if entry.words.len() > 256 {
            work.push_str("#print axioms fragmentBudget\n");
        }
    } else if entry.words.len() > 256 {
        let roots = if multi {
            "ranges.flatMap fun r => r.points.map fun p => p.1.pc"
        } else if entry.uses_blocks() {
            "points.map fun p => p.1.pc"
        } else {
            "[cut.pc]"
        };
        work = format!(
            "{}\ndef headers : List Nat := {roots}\ntheorem fragmentBudget : ((decodeAll words).any fun code => Fragments.fits code headers {} {} allowSplit) = true := by decide +kernel\n#print axioms fragmentBudget\n",
            include_str!("entry/fragments.lean"),
            entry.peak_words,
            entry.path_steps
        );
        stats = format!(
            r#""fragments":{},"peak_words":{},"path_steps":{},"#,
            entry.iterations.len() + 1,
            entry.peak_words,
            entry.path_steps
        );
    }
    let limits = group
        .as_ref()
        .map(|g| {
            format!(
                "def spanLimit : Nat := {}\ndef visitLimit : Nat := {}\n",
                g.span, g.visits
            )
        })
        .unwrap_or_default();
    let proof = format!(
        "{prelude}{}\n{common}{ranges}{limits}{exchange}{}def words : List Nat := {:?}\ndef clobbers : List Nat := {:?}\ndef authored : List {kind} := [{}]\n{work}{check}",
        include_str!("entry/model.lean"),
        program,
        entry.words,
        entry.clobber,
        entry.operands.join(", ")
    );
    let bindings = try_emit_module(
        m,
        EmitOptions {
            external_rt_h: true,
            symbol_prefix: prefix.into(),
            ..Default::default()
        },
    )?;
    let module = &m.name;
    let output = if matches!(m.functions[0].ret_ty, laser_ir::Ty::Record(_)) {
        "eight-byte record output (alignment 4)"
    } else {
        "u32 output slot"
    };
    let mut contract = String::new();
    let mut scope = String::new();
    if values {
        let frame = if procedures.as_ref().is_some_and(|p| p.is_empty()) {
            0
        } else {
            16
        };
        let cursor = if let Some(g) = &group {
            let widths = &g.widths;
            if (g.span, g.visits) != (16, 1024) {
                stats.push_str(&format!(
                    r#""span_limit":{},"visit_limit":{},"#,
                    g.span, g.visits
                ));
            }
            use local::GroupWidth;
            let points = entry
                .iterations
                .iter()
                .zip(widths)
                .map(|(c, k)| {
                    let (lo, hi) = c.interval.unwrap_or((0, u32::MAX));
                    let k = match k {
                        GroupWidth::Fixed(n) => n.to_string(),
                        GroupWidth::Cases => r#""cases""#.into(),
                    };
                    // A register with displacement is not a direct count.
                    // Old readers must not interpret it as one.
                    let count = if c.bias == 0 {
                        format!(r#""remaining":{}"#, c.remaining)
                    } else {
                        format!(
                            r#""remaining_register":{},"remaining_add":{}"#,
                            c.remaining, c.bias
                        )
                    };
                    format!(
                        r#"{{"pc":{},"width":{k},"lo":{lo},"hi_exclusive":{},{count}}}"#,
                        c.pc,
                        u64::from(hi) + 1
                    )
                })
                .collect::<Vec<_>>();
            if let [GroupWidth::Fixed(first), GroupWidth::Fixed(last)] = widths.as_slice() {
                stats.push_str(&format!(r#""group_pairs":{first},"tail_pairs":{last},"#));
            }
            stats.push_str(&format!(r#""group_points":[{}],"#, points.join(",")));
            " Require representable one-past cursors, a disjoint aligned stack, exclusive edits, and a separate aligned writable u32 output even on a miss."
        } else {
            ""
        };
        let ends = if group.is_some() {
            r#","representable_view_ends","disjoint_aligned_stack","aligned_writable_output""#
        } else {
            ""
        };
        contract = format!(
            "/* Value observation for the whole entry. May access skipped cells.\n * Supply aligned initialized live ordinary views with u32 lengths,\n * no overlap involving edits, no observers, concurrent modifications or faults,\n * a separate output and {frame} private stack bytes.{cursor} */\n"
        );
        scope = format!(
            r#""observation":"values","private_frame_bytes":{frame},"requires":["initialized_stable_views","exclusive_edits","no_edit_overlap","separate_output","no_observers_or_faults","aligned_nonwrapping_spans"{ends}],"#
        );
    } else if procedures.is_some() {
        contract.push_str("/* Local procedures with u32 extents. Supply initialized live views,\n * no overlap involving edits, a separate live output, and the usual\n * aligned private stack. This entry saves FP and LR in 16 bytes. */\n");
        scope.push_str(r#""private_frame_bytes":16,"#);
    }
    if let Some((view, number)) = &entry.commute {
        contract = format!(
            "/* Range {number} of {view} may read ahead across independent writes.\n * Requires exclusive initialized ordinary memory, no outside observers,\n * no faults and a separate, live output for the entire call. */\n"
        );
        scope = format!(r#""commute":{{"view":{},"range":{number}}},"#, jstr(view));
    }
    let header = format!(
        "{contract}/* Machine entry ABI requires a valid, aligned {output}\n\
          * disjoint from every view, including all read-only inputs. */\n{}",
        bindings.c_header
    );
    write(&stage.out.join(format!("{module}.h")), &header)?;
    let rust = format!("{contract}{}", bindings.rust_ffi);
    write(&stage.out.join(format!("{module}.rs")), &rust)?;
    write(&stage.out.join("portable.lsrw"), v.witness())?;
    write(&stage.out.join("portable.json"), v.verdict())?;
    let digest = object(stage, &entry, &symbol, procedures.as_deref())?;
    replay(stage, &proof, entry.words.len())?;
    let archive = native::pack_entry(stage, stage.temp("entry.o"), digest.clone())?;
    let report = format!(
        concat!(
            r#"{{"mode":"machine_entry","target":"arm64-apple-darwin","function":{},"symbol":{},"#,
            r#""source_blake3":"{}","machine_blake3":"{}","ir_hash":"{}","interface_blake3":"{}","#,
            r#""witness_blake3":"{}","proof_blake3":"{}","object_blake3":"{}","archive_blake3":"{}","#,
            r#""alignment":{},"clobbers":{:?},"words":{:?},"approved_sites":{},"#,
            r#""model":"{}",{}{}"linked":{},"runtime_binding_verified":false}}"#
        ),
        jstr(&format!("{module}.{name}")),
        jstr(&symbol),
        blake3_hex(v.source().as_bytes()),
        blake3_hex(text.as_bytes()),
        v.ir_hash(),
        v.interface(),
        blake3_hex(v.witness().as_bytes()),
        blake3_hex(proof.as_bytes()),
        digest,
        archive,
        entry.align,
        entry.clobber,
        entry.words,
        v.mask().approved_sites,
        model,
        scope,
        stats,
        link
    );
    write(&stage.out.join("selection.json"), &report)?;
    if blake3_hex(&fs::read(&stage.archive).map_err(io)?) != archive
        || fs::read(path).map_err(io)? != text.as_bytes()
        || (image.map(|p| fs::read(p).map_err(io)).transpose()? != image_data)
    {
        return Err("archive, machine source or linked image changed during proof".into());
    }
    Ok(if json {
        report
    } else {
        format!(
            "{contract}{symbol}: {} proved entry words, {} byte alignment, linked comparison {}",
            entry.words.len(),
            entry.align,
            if image.is_some() {
                "passed"
            } else {
                "not requested"
            }
        )
    })
}
