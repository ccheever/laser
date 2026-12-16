//! @ref LLP 0046.023#revision — run both verifiers on a single
//! snapshot. Only this module can construct the token for word emission.
use super::{portable, validate};
use laser_ir::{IrModule, IrStmt};
use laser_syntax::compact::AsmVariant;
use laser_verify::BoundModule;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const MODEL: &str = include_str!("../../../../lean/LaserCheck/LaserCheck/MachineResult.lean");
const LEMMAS: &str = include_str!("../../../../lean/LaserCheck/LaserCheck/MachineLemmas.lean");
const PIN: &str = include_str!("../../../../lean/LaserCheck/lean-toolchain");
const CLAIM: &str = r#"
namespace Laser.Machine
def claim (p : Program) : Prop :=
  match portable p, machine p with
  | some k, some a => ∀ w : Nat → BitVec 64, k.map (eval w) = a.map (eval w)
  | _, _ => False

theorem asClaim (p : Program) : Equivalent p ↔ claim p := by
  unfold Equivalent claim
  cases portable p <;> cases machine p <;> rfl
"#;

const LOOP_PROOF: &str = r#"  all_goals try simp (disch := simp [advance, Binding.run, List.getD, Op.apply,
    BitVec.add_assoc, BitVec.add_comm, swapMiddle, BitVec.or_comm, BitVec.and_comm])
    only [rev_exact, count_loop, four_loop, wide_exact, pair_exact,
    show BitVec.ofNat 64 0 = 0 from rfl, BitVec.zero_add, BitVec.ofNat_add]
  all_goals try simp only [forall_const, show ∀ x : Word, 0 + x = x from BitVec.zero_add]
"#;

// Avoid distributing AND over large disjunctions in a wide record.
// Finishing by field gives useful failed equalities for swapped operands.
const WIDE: &str = "  all_goals try simp only [complement, BitVec.or_comm, difference_zero, eq_self, and_true, forall_const]";
const STANDARD: &str = r#"  all_goals try solve
    | simp only [complement, BitVec.or_comm, difference_zero, eq_self, and_true, forall_const]
  all_goals simp [difference_zero, complement, highMask, lane_mask, BitVec.and_or_distrib_right, BitVec.and_or_distrib_left,
    BitVec.and_comm, BitVec.or_eq_zero_iff, and_assoc, and_comm, and_left_comm,
    BitVec.add_comm, BitVec.mul_comm]"#;

const PROOF: &str = r#"
set_option maxRecDepth 4096 in
set_option linter.unusedSimpArgs false in
theorem result@INDEX@_@TAG@ : claim packet@INDEX@ := by
  apply (asClaim _).mp
  decode_closed
  simp only [agree, List.map_cons, List.map_nil, List.cons.injEq, and_true, eval, evalState, Op.apply, top, larger_lt@MAXIMUM@]
@LOOP@  all_goals try (intros; rfl)
  all_goals try (intros; repeat' apply And.intro; all_goals rfl)
  all_goals try simp only [Rel.test]
  all_goals try simp only [lastLane, clearHigh, BitVec.rotateRight_def]
@FINISH@
  all_goals intros; repeat' apply And.intro
  all_goals rfl
#print axioms result@INDEX@_@TAG@
"#;

pub struct Selection {
    pub function: String,
    pub words: Vec<u32>,
    pub guarded_sites: Vec<u32>,
    pub bytes: u16,
    pub layout: Vec<laser_syntax::compact::MachineInput>,
    pub registers: Vec<laser_syntax::compact::MachineLocation>,
    pub site_inputs: Vec<usize>,
    pub outputs: Vec<laser_syntax::compact::MachineLocation>,
    pub stores: Option<laser_syntax::compact::ResultStores>,
}

// @ref LLP 0046.025#revision — validate the complete declaration
// set even if all implementations will use portable K.
struct Block<'a> {
    variant: &'a AsmVariant,
    leaf: &'a laser_syntax::compact::MachineLeaf,
    function: &'a laser_ir::IrFunction,
    row: Option<&'a laser_ir::RecordDef>,
}

fn blocks<'a>(module: &'a BoundModule<'_>) -> Result<Vec<Block<'a>>, String> {
    declarations(module.module(), module.variants())
}

// @ref LLP 0046.030#revision — inspect every declaration without
// a verification token or an emitter. A request remains unchecked.
pub fn inspect_selection(module: &IrModule, variants: &[AsmVariant]) -> Result<(), String> {
    crate::assembly::standalone(module, &crate::EmitOptions::default())?;
    for block in declarations(module, variants)? {
        let reference = format!("__k_reference_{}", block.function.name);
        if module.functions.iter().any(|f| f.name == reference) {
            return Err("reference symbol collision".into());
        }
    }
    Ok(())
}

fn declarations<'a>(
    module: &'a IrModule,
    variants: &'a [AsmVariant],
) -> Result<Vec<Block<'a>>, String> {
    if !(1..=32).contains(&variants.len())
        || !module.imported_fns.is_empty()
        || !module.imported_roms.is_empty()
        || !module.externs.is_empty()
        || module.functions.iter().any(|f| {
            f.certify
                != laser_ir::CertifySet {
                    no_alloc: f.certify.no_alloc,
                    ..Default::default()
                }
        })
    {
        return Err("expected a standalone module with 1–32 Arm64 fixed bodies and only no_alloc certificates".into());
    }
    let mut names = BTreeSet::new();
    let mut result = Vec::new();
    for variant in variants {
        let name = variant.function();
        let leaf = variant
            .fixed()
            .ok_or("expected fixed or block instructions")?;
        if variant.arch() != "arm64" || !names.insert(name) {
            return Err("expected one Arm64 machine body per selection".into());
        }
        let f = module
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or("unknown selection")?;
        let reserved = format!("__k_fixed_{name}");
        if module.functions.iter().any(|g| g.name == reserved) {
            return Err("fixed symbol collision".into());
        }
        let row = validate(module, f, variant, leaf)?;
        result.push(Block {
            variant,
            leaf,
            function: f,
            row,
        });
    }
    Ok(result)
}

pub fn emit_portable_blocks(
    module: &BoundModule<'_>,
    opts: crate::EmitOptions,
    record: Option<&str>,
) -> Result<crate::EmittedBundle, String> {
    crate::assembly::standalone(module.module(), &opts)?;
    blocks(module)?;
    let mut result = if let Some(name) = record {
        if module.variants().iter().any(|v| v.function() == name) {
            return Err(format!(
                "cannot apply --inline-record to assembly function {name}"
            ));
        }
        crate::emit_named_record(module.module(), name, opts)
    } else {
        crate::try_emit_module(module.module(), opts)
    }?;
    result.c_source.push('\n');
    result.c_source.push_str(super::TARGET_CHECK);
    Ok(result)
}

pub struct Proved<'a> {
    module: &'a IrModule,
    variants: Vec<AsmVariant>,
    portable: Vec<String>,
    script: String,
    reports: String,
    selections: Vec<Selection>,
}

impl<'a> Proved<'a> {
    pub fn check(
        module: &'a BoundModule<'_>,
        only: Option<&str>,
        file: &Path,
        digest: fn(&[u8]) -> String,
    ) -> Result<Self, String> {
        let all = blocks(module)?;
        let source_digest = digest(module.source().as_bytes());
        let mut requested = BTreeSet::new();
        if let Some(names) = only {
            for name in names.split(',') {
                if !all.iter().any(|b| b.function.name == name) {
                    return Err(format!(
                        "--asm-only expects a declared Arm64 alternative, got {name:?}"
                    ));
                }
                if !requested.insert(name) {
                    return Err(format!("duplicate --asm-only function {name}"));
                }
            }
        }
        let module = module.module();
        let valid = |s: &str| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit());
        if !valid(&source_digest) {
            return Err("invalid selection identity".into());
        }
        let version = PIN
            .trim()
            .strip_prefix("leanprover/lean4:v")
            .ok_or("unknown Lean pin")?;
        // @ref LLP 0046.031#compiler-cost — never specialize the
        // interpreters or claim. Include optional derivations only for
        // selected instructions and loops, even in mixed modules.
        let mut loops = false;
        let mut maximum = false;
        let mut projection = false;
        for block in &all {
            if only.is_some() && !requested.contains(block.function.name.as_str()) {
                continue;
            }
            loops |= block
                .function
                .body
                .iter()
                .any(|s| matches!(s, IrStmt::ForCounted { .. }));
            projection |= block
                .leaf
                .output_registers()
                .iter()
                .any(|r| matches!(r, laser_syntax::compact::MachineLocation::Lane(..)));
            for &(_, word) in block.leaf.code() {
                loops |= word & 0xfffffc00 == 0x4e205800;
                maximum |= word & 0xfffffc00 == 0x6e30a800;
                projection |= matches!(word & 0xfffffc00, 0x4e083c00 | 0x4e183c00)
                    || matches!(word & 0xffe0fc00, 0x4ea01c00 | 0x4e601c00 | 0x6e201c00);
            }
        }
        // @ref LLP 0046.038#revision — embed the decoder exactly once.
        let extra = LEMMAS
            .strip_prefix("import LaserCheck.MachineResult\n")
            .ok_or("unexpected machine lemma imports")?;
        let (counts, extra) = extra
            .split_once("-- Maximum lemmas.")
            .ok_or("missing maximum proofs")?;
        let (peaks, lanes) = extra
            .split_once("-- Projection lemmas.")
            .ok_or("missing projection proofs")?;
        let proof = PROOF
            .replace("@LOOP@", if loops { LOOP_PROOF } else { "" })
            .replace("@MAXIMUM@", if maximum { ", peak_lt" } else { "" });
        let mut script = String::from(MODEL);
        if loops {
            script.push_str(counts)
        }
        if maximum {
            script.push_str(peaks)
        }
        if projection {
            script.push_str(lanes)
        }
        script.push_str(&format!("\n-- Source BLAKE3 {source_digest}\n#guard Lean.versionString == \"{version}\"\n{CLAIM}"));
        let mut selections = Vec::new();
        let mut variants = Vec::new();
        let mut portable = Vec::new();
        for (index, block) in all.into_iter().enumerate() {
            let Block {
                variant,
                leaf,
                function: f,
                row,
            } = block;
            let name = variant.function();
            let selected = only.is_none() || requested.contains(name);
            // Bind identical packets under different names to different
            // reports. Encode names as bytes, never Lean identifiers.
            script.push_str(&format!(
                "\n-- Alternative {index} {:?} selected {selected}\n",
                name.as_bytes()
            ));
            if !selected {
                portable.push(name.to_owned());
                continue;
            }
            variants.push(variant.clone());
            let i = selections.len();
            let bytes = leaf.read_bytes();
            let layout = leaf
                .layout()
                .iter()
                .map(|p| (p.unit, p.bytes))
                .collect::<Vec<_>>();
            let k = portable::extract(f, leaf, row).map_err(|e| format!("{name}: {e}"))?;
            let inputs = leaf
                .input_registers()
                .iter()
                .map(|r| r.proof_code())
                .collect::<Vec<_>>();
            let outputs = match row {
                Some(row) => row
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, field)| {
                        leaf.field_register(i, &field.name)
                            .ok_or("missing result register")
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                None => leaf.output_registers().to_vec(),
            };
            let codes = outputs.iter().map(|r| r.proof_code()).collect::<Vec<_>>();
            let destination = leaf.stores().map_or_else(
                || "none".into(),
                |s| format!("some ({}, {})", s.base, s.count),
            );
            let mut guarded_sites = Vec::new();
            let mut site_inputs = Vec::new();
            for stmt in &f.body {
                let (slice, site, unit) = match stmt {
                    IrStmt::SliceReadLe { slice, site_id, .. } => (slice, site_id, 1),
                    IrStmt::SliceLoad { slice, site_id, .. } => (slice, site_id, 8),
                    _ => continue,
                };
                let arg = f
                    .params
                    .iter()
                    .position(|id| id == slice)
                    .ok_or("unexpected view")?;
                if layout[arg].0 != unit {
                    return Err("unexpected site type".into());
                }
                guarded_sites.push(*site);
                site_inputs.push(arg);
            }
            if guarded_sites.len() * 8 != usize::from(bytes)
                || guarded_sites != laser_ir::site_ids::function_site_ids(f)
            {
                return Err(format!("{name}: displaced checks differ from prefix reads"));
            }
            let (mut x, mut v) = (0u32, 0u32);
            for reg in leaf.writes() {
                let (mask, index, bound) = if let Some(n) = reg.strip_prefix('x') {
                    (&mut x, n, 16)
                } else {
                    (&mut v, reg.strip_prefix('v').ok_or("unknown clobber")?, 8)
                };
                let n = index
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n < bound)
                    .ok_or("bad register")?;
                *mask |= 1 << n;
            }
            let words = leaf.code().iter().map(|item| item.1).collect::<Vec<_>>();
            // Only typed values and closed tags enter Lean. Neither source
            // identifiers nor user-provided assembly text become proof code.
            script.push_str(&format!(
                "\ndef packet{i} : Program := ⟨{inputs:?}, {}, {codes:?}, {destination}, {layout:?}, {x}, {v}, {}, {}, {}, {words:?}, {}, {:?}⟩\n",
                k.results.len(),leaf.reads_flags(),leaf.writes_flags(),!leaf.block(),k.lean(),k.results));
            let finish = if outputs.len() > 6 { WIDE } else { STANDARD };
            script.push_str(
                &proof
                    .replace("@INDEX@", &i.to_string())
                    .replace("@FINISH@", finish),
            );
            selections.push(Selection {
                function: name.into(),
                words,
                guarded_sites,
                bytes,
                layout: leaf.layout().to_vec(),
                registers: leaf.input_registers().to_vec(),
                site_inputs,
                outputs,
                stores: leaf.stores(),
            });
        }
        if variants.is_empty() || only.is_some() && variants.len() != requested.len() {
            return Err("incomplete Arm64 selection".into());
        }
        script.push_str("\nend Laser.Machine\n");
        let tag = digest(script.as_bytes());
        if !valid(&tag) {
            return Err("invalid proof identity".into());
        }
        let script = script.replace("@TAG@", &tag);
        let reports = run(&script, file)?;
        axioms(&reports, &tag, variants.len())?;
        Ok(Self {
            module,
            variants,
            portable,
            script,
            reports,
            selections,
        })
    }

    pub(crate) fn inputs(&self) -> (&IrModule, &[AsmVariant]) {
        (self.module, &self.variants)
    }
    pub fn portable(&self) -> &[String] {
        &self.portable
    }
    pub fn script(&self) -> &str {
        &self.script
    }
    pub fn reports(&self) -> &str {
        &self.reports
    }
    pub fn selections(&self) -> &[Selection] {
        &self.selections
    }
}

fn axioms(report: &str, tag: &str, count: usize) -> Result<(), String> {
    // Lean may wrap a long list after a comma. Every other byte of the
    // declaration name, count, order and result format must match.
    let text = report.replace(",\n ", ", ");
    let mut lines = text.lines();
    for i in 0..count {
        let name = format!("'Laser.Machine.result{i}_{tag}' ");
        let suffix = lines
            .next()
            .and_then(|line| line.strip_prefix(&name))
            .ok_or("missing or stale machine proof report")?;
        if suffix == "does not depend on any axioms" {
            continue;
        }
        let list = suffix
            .strip_prefix("depends on axioms: [")
            .and_then(|s| s.strip_suffix(']'))
            .ok_or("unrecognized machine proof report")?;
        let mut used = BTreeSet::new();
        for a in list.split(", ") {
            if !matches!(a, "propext" | "Classical.choice" | "Quot.sound") || !used.insert(a) {
                return Err("unexpected axiom in machine proof".into());
            }
        }
    }
    if lines.next().is_some() {
        return Err("extra machine proof report".into());
    }
    Ok(())
}

fn run(src: &str, file: &Path) -> Result<String, String> {
    use std::io::{Seek, Write};
    let io = |e: std::io::Error| e.to_string();
    let mut input = std::fs::File::options()
        .create_new(true)
        .read(true)
        .write(true)
        .open(file)
        .map_err(io)?;
    input.write_all(src.as_bytes()).map_err(io)?;
    input.rewind().map_err(io)?;
    let mut command = Command::new("lean");
    command
        .env("ELAN_TOOLCHAIN", PIN.trim())
        .args(["-M", "2048", "-DwarningAsError=true", "--stdin"])
        .stdin(input);
    laser_verify::lean_mask::bounded_replay(&mut command, &file.with_extension("report"), 65536, 45)
        .map_err(|e| format!("Lean did not prove the selected computation: {e}"))
}

#[test]
fn axiom_reports_identify_every_statement() {
    let good =
        "'Laser.Machine.result0_ab' depends on axioms: [propext,\n Classical.choice, Quot.sound]\n";
    assert!(axioms(good, "ab", 1).is_ok());
    for s in [
        "".into(),
        good.repeat(2),
        good.replace("ab'", "ba'"),
        good.replace("Quot.sound", "sorryAx"),
        good.replace("propext", "Quot.sound"),
    ] {
        assert!(axioms(&s, "ab", 1).is_err(), "{s}");
    }
    assert!(axioms(good, "ab", 2).is_err());
}
