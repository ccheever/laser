//! @ref LLP 0046.023#revision — run both verifiers on a single
//! snapshot. Only this module can construct the token for word emission.
use super::{portable, validate};
use laser_ir::{IrModule, IrStmt};
use laser_syntax::compact::{AsmVariant, MachineLocation};
use laser_verify::BoundModule;
use std::collections::{BTreeMap, BTreeSet};
mod regroup;
use std::path::Path;
use std::process::Command;

const CLOSE: &str = "\nend Laser.Machine\n";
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

// @ref LLP 0049.012.000#revision — normalize only the applicable
// packet. A sibling can use the older count-loop proof in this script.
fn packed_proof(stmts: &[IrStmt], widening: bool) -> &'static str {
    // @ref LLP 0049.013.000#revision — the portable body can use
    // scalar arithmetic even when the selected instructions widen.
    if widening {
        WIDENING_PROOF
    } else if stmts.iter().any(|s| {
        matches!(s, IrStmt::BuiltinCall { name, .. } if super::packed_tag(name).is_some())
    }) {
        PACKED_PROOF
    } else {
        ""
    }
}

// @ref LLP 0049.016.000#revision — normalize commutative arguments
// before rfl expands two packed values. Never sort encoded operands.
const PACKED_PROOF: &str = r#"  all_goals try simp only [pack_count, pack_add, pack_word,
    byteAdd_comm, BitVec.xor_comm,
    pack_bor, pack_eor, pack_bic, horizontal16, sum_packed, BitVec.ofNat_add, complement]
"#;

const WIDENING_PROOF: &str = r#"  all_goals try simp (disch := decide) only [pack_pairs, pack_wide, pack_product, lower32, upper32,
    fieldAdd_comm, byteAdd_comm, BitVec.xor_comm, wide_exact, pair_last, add_last, pack_count, pack_add, pack_word,
    pack_bor, pack_eor, pack_bic, horizontal16, sum_packed, BitVec.ofNat_add, complement]
"#;

const LOOP_PROOF: &str = r#"  all_goals try simp (disch := first | decide | (try simp only [allRows]); intros; simp [lows, advance,
    Binding.run, List.getD, Op.apply, BitVec.add_assoc, BitVec.add_comm, swapMiddle,
    BitVec.or_comm, BitVec.and_comm])
    only [rev_exact, count_loop, horizontal16, sum_add_exact, sum_exact, pair_exact,
    show 8*8 = 64 from rfl,
    show BitVec.ofNat 64 0 = 0 from rfl, BitVec.zero_add, BitVec.add_zero, BitVec.ofNat_add,
    BitVec.add_assoc, BitVec.add_comm, swapMiddle]
  all_goals try simp [List.getD, bitTotal, BitVec.add_assoc, BitVec.add_comm, swapMiddle, forall_const, show ∀ x : Word, 0 + x = x from BitVec.zero_add]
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
@PACKED@@LOOP@@SMALL@  all_goals try (intros; rfl)
  all_goals try (intros; repeat' apply And.intro; all_goals rfl)
  all_goals try simp only [Rel.test]
  all_goals try simp only [lastLane, clearHigh, BitVec.rotateRight_def]
@FINISH@
  all_goals intros; repeat' apply And.intro
  all_goals rfl
#print axioms result@INDEX@_@TAG@
"#;

pub struct ReverseEvidence {
    pub indexed: Option<usize>,
    pub edits: Vec<bool>,
    pub displaced: Vec<u32>,
}

pub struct Selection {
    pub reverse: Option<ReverseEvidence>,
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
enum Kind<'a> {
    Fixed(&'a laser_syntax::compact::MachineLeaf),
    Reverse(&'a laser_syntax::compact::ReverseLoop),
}
struct Block<'a> {
    variant: &'a AsmVariant,
    kind: Kind<'a>,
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
        return Err("expected a module with 1–32 Arm64 machine bodies and only no_alloc certificates".into());
    }
    let mut names = BTreeSet::new();
    let mut result = Vec::new();
    for variant in variants {
        let name = variant.function();
        if variant.arch() != "arm64" || !names.insert(name) {
            return Err("expected one Arm64 machine body per selection".into());
        }
        let f = module
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or("unknown selection")?;
        let (kind, row, reserved) = match (variant.fixed(), variant.reverse()) {
            (Some(leaf), None) => (
                Kind::Fixed(leaf),
                validate(module, f, variant, leaf)?,
                format!("__k_fixed_{name}"),
            ),
            (None, Some(spec)) => (
                Kind::Reverse(spec),
                Some(crate::reverse::validate(module, f, variant, spec)?),
                format!("__k_reverse_{name}"),
            ),
            _ => return Err("expected fixed, block or reverse instructions".into()),
        };
        if module.functions.iter().any(|g| g.name == reserved) {
            return Err("fixed symbol collision".into());
        }
        result.push(Block {
            variant,
            kind,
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
    crate::assembly::eligible(module.module(), &opts, true)?;
    blocks(module)?;
    let mut emitter = crate::emit::CEmitter::new(module.module(), opts);
    emitter.check_reverse_exports = module.variants().iter().any(|v| v.reverse().is_some());
    if let Some(name) = record {
        if module.variants().iter().any(|v| v.function() == name) {
            return Err(format!(
                "cannot apply --inline-record to assembly function {name}"
            ));
        }
        crate::inline_records::apply_named(&mut emitter, name)?;
    }
    let mut result = emitter.try_finish(&[])?;
    result.c_source.push('\n');
    result.c_source.push_str(super::TARGET_CHECK);
    Ok(result)
}

pub struct Proved<'a> {
    module: &'a IrModule,
    variants: Vec<AsmVariant>,
    pub(crate) check_reverse_exports: bool,
    portable: Vec<String>,
    tag: String,
    packet_start: usize,
    fixed_declarations: Option<String>,
    script: String,
    reports: String,
    selections: Vec<Selection>,
    keys: BTreeMap<usize, (portable::ReductionKey, String)>,
    observations: BTreeMap<usize, portable::ZeroHint>,
    regrouped: BTreeSet<usize>,
}

impl<'a> Proved<'a> {
    pub fn check(
        module: &'a BoundModule<'_>,
        only: Option<&str>,
        file: &Path,
        digest: fn(&[u8]) -> String,
    ) -> Result<Self, String> {
        let all = blocks(module)?;
        let check_reverse_exports = module.variants().iter().any(|v| v.reverse().is_some());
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
        let portable_ids = [
            digest(module.ir_hash().as_bytes()),
            digest(module.witness().as_bytes()),
            digest(module.verdict().as_bytes()),
        ];
        let module = module.module();
        let valid = |s: &str| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit());
        if !valid(&source_digest) || portable_ids.iter().any(|s| !valid(s)) {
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
        let mut packed = false;
        let mut widening = false;
        let mut projection = false;
        let (mut fixed, mut reverse, mut indexed) = (false, false, false);
        for block in &all {
            if only.is_some() && !requested.contains(block.function.name.as_str()) {
                continue;
            }
            let Kind::Fixed(leaf) = block.kind else {
                reverse = true;
                indexed |= block
                    .variant
                    .reverse()
                    .is_some_and(|r| r.source().is_some());
                continue;
            };
            fixed = true;
            widening |= leaf.uses_widening();
            packed |= !packed_proof(&block.function.body, leaf.uses_widening()).is_empty();
            loops |= block
                .function
                .body
                .iter()
                .any(|s| matches!(s, IrStmt::ForCounted { .. }));
            projection |= leaf
                .output_registers()
                .iter()
                .any(|r| matches!(r, laser_syntax::compact::MachineLocation::Lane(..)));
            for &(_, word) in leaf.code() {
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
        let (lanes, bytes) = lanes
            .split_once("-- Packed lemmas.")
            .ok_or("missing packed proofs")?;
        let (bytes, pairs) = bytes
            .split_once("-- Widening lemmas.")
            .ok_or("missing widening proofs")?;
        let proof = PROOF
            .replace("@LOOP@", if loops { LOOP_PROOF } else { "" })
            .replace("@MAXIMUM@", if maximum { ", peak_lt" } else { "" });
        // @ref LLP 0046.042#revision — one Lean run per selected
        // batch. Include the counted decoder only when actually used.
        let mut script = String::new();
        if fixed {
            script.push_str(MODEL);
        }
        if reverse {
            let mut model = crate::reverse::proof::MODEL;
            if !indexed {
                model = model
                    .split_once(
                        "-- @ref LLP 0046.043#revision — descriptor-controlled indexed reads.",
                    )
                    .ok_or("missing indexed model")?
                    .0;
            }
            if fixed {
                let (_, body) = model
                    .split_once("namespace Laser.Reverse")
                    .ok_or("missing reverse model")?;
                script.push_str("\nnamespace Laser.Reverse");
                script.push_str(body);
            } else {
                script.push_str(model);
            }
            script.push_str(&format!(
                "\n-- Portable identities {portable_ids:?}, release, no instrumented fuel\n"
            ));
        }
        if loops || packed {
            script.push_str(counts)
        }
        if maximum {
            script.push_str(peaks)
        }
        if projection || packed {
            script.push_str(lanes)
        }
        if packed {
            script.push_str(bytes)
        }
        if widening {
            script.push_str(pairs)
        }
        let claim = if fixed {
            CLAIM
        } else {
            "\nnamespace Laser.Machine\n"
        };
        script.push_str(&format!("\n-- Source BLAKE3 {source_digest}\n#guard Lean.versionString == \"{version}\"\n{claim}"));
        // @ref LLP 0049.012.003#revision — the prelude is closed here.
        // Only the provider declarations use the later theorem tag.
        let packet_start = script.len();
        // @ref LLP 0049.012.004#revision — keep a projection of the
        // fixed declarations only in a mixed proof. Preserve original
        // packet numbers and the theorem tag of the complete script.
        let mixed = reverse || all.iter().any(|b| {
            (only.is_none() || requested.contains(b.function.name.as_str()))
                && matches!(&b.kind, Kind::Fixed(leaf) if leaf.stores().is_some())
        });
        let mut fixed_declarations = mixed.then(String::new);
        let mut selections = Vec::new();
        let mut keys = BTreeMap::new();
        let mut observations = BTreeMap::new();
        let mut variants = Vec::new();
        let mut portable = Vec::new();
        for (index, block) in all.into_iter().enumerate() {
            let Block {
                variant,
                kind,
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
            let leaf = match kind {
                Kind::Reverse(spec) => {
                    selections.push(crate::reverse::proof::packet(i, &mut script, f, spec)?);
                    continue;
                }
                Kind::Fixed(leaf) => leaf,
            };
            let bytes = leaf.read_bytes();
            let layout = leaf
                .layout()
                .iter()
                .map(|p| (p.unit, p.bytes))
                .collect::<Vec<_>>();
            let k = portable::extract(f, leaf, row).map_err(|e| format!("{name}: {e}"))?;
            // @ref LLP 0049.016.006#revision — distinct physical locations
            // must remain distinct across the untyped Lean packet boundary.
            let codes_for = |registers: &[MachineLocation]| {
                registers
                    .iter()
                    .map(|&r| {
                        r.admissible()
                            .then(|| r.proof_code())
                            .ok_or("bad register location")
                    })
                    .collect::<Result<Vec<_>, _>>()
            };
            let inputs = codes_for(leaf.input_registers())?;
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
            let codes = codes_for(&outputs)?;
            let destination = leaf.stores().map_or_else(
                || "none".into(),
                |s| format!("some ({}, {})", s.base, s.count),
            );
            let mut guarded_bytes = 0usize;
            let mut guarded_sites = Vec::new();
            let mut site_inputs = Vec::new();
            for stmt in &f.body {
                let (slice, site, unit) = match stmt {
                    IrStmt::SliceReadLe { slice, site_id, .. } => (slice, site_id, 1),
                    IrStmt::SliceLoad {
                        slice,
                        dst,
                        site_id,
                        ..
                    } => (
                        slice,
                        site_id,
                        super::load_unit(f, *dst).ok_or("invalid load type")?,
                    ),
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
                guarded_bytes += usize::from(super::stride(unit));
                guarded_sites.push(*site);
                site_inputs.push(arg);
            }
            if guarded_bytes != usize::from(bytes)
                || guarded_sites != laser_ir::site_ids::function_site_ids(f)
            {
                return Err(format!("{name}: displaced checks differ from prefix reads"));
            }
            let (mut x, mut v) = (0u32, 0u32);
            for reg in leaf.writes() {
                let (mask, place) = if let Some(n) = reg.strip_prefix('x') {
                    (
                        &mut x,
                        MachineLocation::X(n.parse().map_err(|_| "bad X clobber")?),
                    )
                } else {
                    let n = reg.strip_prefix('v').ok_or("unknown clobber")?;
                    (
                        &mut v,
                        MachineLocation::Lane(n.parse().map_err(|_| "bad V clobber")?, 0),
                    )
                };
                if !place.admissible() {
                    return Err("bad register".into());
                }
                let (MachineLocation::X(n) | MachineLocation::Lane(n, _)) = place;
                *mask |= 1 << n;
            }
            let words = leaf.code().iter().map(|item| item.1).collect::<Vec<_>>();
            // Only typed values and closed tags enter Lean. Neither source
            // identifiers nor user-provided assembly text become proof code.
            // @ref LLP 0049.012.002#revision — bind each proof packet
            // to its provider-local typed function before selection export.
            if row.is_none() && let Some(hint) = k.zero_hint() {
                observations.insert(i, hint);
            }
            if let Some(key) = k.reduction() {
                keys.insert(i, key);
            }
            let start = script.len();
            script.push_str(&format!("\ndef packet{i}_function : Nat := {}\n", f.id.0));
            script.push_str(&format!(
                "\ndef packet{i} : Program := ⟨{inputs:?}, {}, {codes:?}, {destination}, {layout:?}, {x}, {v}, {}, {}, {}, {words:?}, {}, {:?}⟩\n",
                k.results.len(),leaf.reads_flags(),leaf.writes_flags(),!leaf.block(),k.lean(),k.results));
            // @ref LLP 0049.017.007#revision — a short counted body can
            // capture a widened load. Unfold bounded recurrences only.
            let small = if f.body.iter().any(|s| matches!(s,
                IrStmt::ForCounted { end: laser_ir::PureExpr::Int(1..=4, ..), .. }
            )) {
                "  all_goals try solve | simp [project, runSteps, advance, Binding.run, Op.apply, List.getD]\n"
            } else {
                ""
            };
            let finish = if outputs.len() > 6 { WIDE } else { STANDARD };
            // Keep failed equality checks symbolic too. Expanding every
            // lane while comparing different inputs can exhaust replay.
            if !packed_proof(&f.body, leaf.uses_widening()).is_empty() {
                script.push_str("\nattribute [local irreducible] fieldAdd byteAdd in\n");
            }
            script.push_str(
                &proof
                    .replace("@INDEX@", &i.to_string())
                    .replace("@PACKED@", packed_proof(&f.body, leaf.uses_widening()))
                    .replace("@SMALL@", small)
                    .replace("@FINISH@", finish),
            );
            if leaf.stores().is_none() && let Some(body) = &mut fixed_declarations {
                body.push_str(&script[start..]);
            }
            selections.push(Selection {
                reverse: None,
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
        script.push_str(CLOSE);
        let started = std::time::Instant::now();
        let mut regrouped = BTreeSet::new();
        let alternate = file.with_extension("ac.lean");
        let (tag, script, reports) = loop {
            let tag = digest(script.as_bytes());
            if !valid(&tag) {
                return Err("invalid proof identity".into());
            }
            let tagged = script.replace("@TAG@", &tag);
            if !regrouped.is_empty() {
                let seconds = 44u64.saturating_sub(started.elapsed().as_secs());
                if seconds == 0 {
                    return Err("no time remaining for reduction proof".into());
                }
                let reports = run(&tagged, &alternate, seconds)?;
                break (tag, tagged, reports);
            }
            match run(&tagged, file, 45) {
                Ok(reports) => break (tag, tagged, reports),
                Err(error) => {
                    regrouped = regroup::retry(&error, file, &script, &tag, keys.keys().copied()).ok_or(error)?;
                    script = regroup::strengthen(&script, &regrouped);
                    fixed_declarations =
                        fixed_declarations.map(|s| regroup::strengthen(&s, &regrouped));
                }
            }
        };
        axioms(&reports, &tag, variants.len())?;
        Ok(Self {
            module,
            variants,
            check_reverse_exports,
            portable,
            fixed_declarations: fixed_declarations.map(|body| body.replace("@TAG@", &tag)),
            tag,
            packet_start,
            script,
            reports,
            selections,
            keys,
            observations,
            regrouped,
        })
    }

    pub(crate) fn inputs(&self) -> Result<(&IrModule, &[AsmVariant]), String> {
        if self.variants.len() != self.selections.len() {
            return Err("missing machine proof".into());
        }
        for (v, s) in self.variants.iter().zip(&self.selections) {
            let bound = match (v.fixed(), v.reverse(), &s.reverse) {
                (Some(leaf), None, None) => {
                    leaf.code().iter().map(|x| x.1).eq(s.words.iter().copied())
                }
                (None, Some(spec), Some(e)) => {
                    spec.words() == s.words
                        && spec.edits() == e.edits
                        && spec.source() == e.indexed
                        && spec.lanes() == s.outputs.len()
                }
                _ => false,
            };
            if v.function() != s.function || !bound {
                return Err("selected body differs from machine proof".into());
            }
        }
        Ok((self.module, &self.variants))
    }
    pub fn portable(&self) -> &[String] {
        &self.portable
    }
    // Keep standalone scripts specialized. A combined replay needs
    // one type universe and one copy of every fixed-block derivation.
    pub fn caller_library() -> Result<String, String> {
        let lemmas = LEMMAS
            .strip_prefix("import LaserCheck.MachineResult\n")
            .ok_or("unexpected machine lemma imports")?;
        let pin = PIN.trim().strip_prefix("leanprover/lean4:v").ok_or("unknown Lean pin")?;
        Ok(format!("{MODEL}\n{lemmas}\n#guard Lean.versionString == \"{pin}\"\n{CLAIM}\nend Laser.Machine\n"))
    }
    pub fn packet_range(&self) -> std::ops::Range<usize> {
        self.packet_start..self.script.len() - CLOSE.len()
    }
    pub fn projected_declarations(&self) -> Option<&str> {
        self.fixed_declarations.as_deref()
    }
    pub fn theorem_tag(&self) -> &str {
        &self.tag
    }
    pub fn script(&self) -> &str {
        &self.script
    }
    pub fn reports(&self) -> &str {
        &self.reports
    }
    pub fn reduction_key(&self, i: usize) -> Option<&(portable::ReductionKey, String)> {
        self.keys.get(&i)
    }
    pub fn zero_hint(&self, i: usize) -> Option<&portable::ZeroHint> {
        self.observations.get(&i)
    }
    pub fn regrouped(&self) -> &BTreeSet<usize> {
        &self.regrouped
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
        axiom_line(lines.next().ok_or("missing or stale machine proof report")?, i, tag)?;
    }
    if lines.next().is_some() {
        return Err("extra machine proof report".into());
    }
    Ok(())
}

fn axiom_line(line: &str, i: usize, tag: &str) -> Result<(), String> {
    let name = format!("'Laser.Machine.result{i}_{tag}' ");
    let suffix = line.strip_prefix(&name).ok_or("missing or stale machine proof report")?;
    if suffix == "does not depend on any axioms" {
        return Ok(());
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
    Ok(())
}

fn run(src: &str, file: &Path, seconds: u64) -> Result<String, String> {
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
    laser_verify::lean_mask::bounded_replay(
        &mut command,
        &file.with_extension("report"),
        65536,
        seconds,
    )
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
