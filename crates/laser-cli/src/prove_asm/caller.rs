//! @ref LLP 0049.012.002#revision — optional caller equations for
//! independent proofs. These terms never authorize check removal.
use super::{BoundModule, ProvedAssembly, jstr};
use laser_ir::{IrFunction, IrModule, LocalId, ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

mod body;
mod compare;
mod context;
mod fixed;
mod fold;
mod observation;
mod providers;
mod reductions;
mod reference;
mod schedule;
use providers::{Binding, PacketsByFunction};
pub(super) use reference::{export, reference};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Side {
    Solo,
    Frozen,
    Live,
}

const PIN: &str = include_str!("../../../../lean/LaserCheck/lean-toolchain");
type Result<T> = std::result::Result<T, String>;
const WORD: Ty = Ty::Scalar(ScalarTy::U64);
const INDEX: Ty = Ty::Scalar(ScalarTy::U32);
// @ref LLP 0049.017.000#revision — keep input width distinct from
// the accumulator. These are ordinary model arguments, never packets.
const VIEW32: Ty = Ty::Slice {
    elem: ScalarTy::U32,
    writable: false,
};
const VIEW: Ty = Ty::Slice {
    elem: ScalarTy::U64,
    writable: false,
};

// Capture the actual selected subsequence, including its proof names.
// An unsupported selected target must never fall back to its K body.
pub(super) struct Packets {
    module: String,
    tag: String,
    script: String,
    range: Option<std::ops::Range<usize>>,
    blocks: Vec<(String, Option<Packet>)>,
}

#[derive(Clone)]
struct Packet {
    index: usize,
    zero: Option<laser_emit_c::ZeroHint>,
    reduction: Option<(laser_emit_c::ReductionKey, String)>,
    layout: Vec<(u8, u8)>,
    inputs: Vec<usize>,
    outputs: Vec<usize>,
}

impl Packets {
    pub(super) fn new(module: &str, p: &ProvedAssembly<'_>) -> Self {
        let blocks = p
            .selections()
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let supported = s.reverse.is_none() && s.stores.is_none();
                let packet = supported.then(|| Packet {
                    index: i,
                    zero: p.zero_hint(i).cloned(),
                    reduction: p.reduction_key(i).cloned(),
                    layout: s.layout.iter().map(|p| (p.unit, p.bytes)).collect(),
                    inputs: s.registers.iter().map(|r| r.proof_code()).collect(),
                    outputs: s.outputs.iter().map(|r| r.proof_code()).collect(),
                });
                (s.function.clone(), packet)
            })
            .collect();
        Self {
            module: module.into(),
            tag: p.theorem_tag().into(),
            // Pure fixed providers need one owned script and its range.
            // A mixed provider already has a smaller, closed projection.
            range: p
                .projected_declarations()
                .is_none()
                .then(|| p.packet_range()),
            script: p
                .projected_declarations()
                .unwrap_or_else(|| p.script())
                .into(),
            blocks,
        }
    }
}

fn local(id: LocalId) -> String {
    format!("v{}", id.0)
}

fn shape(m: &IrModule, t: Ty) -> Result<String> {
    match t {
        WORD => Ok("Word".into()),
        INDEX => Ok("Nat".into()),
        VIEW => Ok("List Word".into()),
        VIEW32 => Ok("List (BitVec 32)".into()),
        Ty::Scalar(ScalarTy::Bool) => Ok("Bool".into()),
        Ty::Record(id) => {
            let fields = &m.record(id).fields;
            if fields.is_empty() || fields.iter().any(|f| f.ty != WORD) {
                return Err("expected a product of u64 fields".into());
            }
            Ok(vec!["Word"; fields.len()].join(" × "))
        }
        _ => Err(format!("unsupported caller type {t:?}")),
    }
}

fn binders(m: &IrModule, f: &IrFunction, ids: &[LocalId]) -> Result<String> {
    let mut s = String::new();
    for &id in ids {
        let ty = shape(m, f.locals[id.0 as usize].ty)?;
        write!(s, " ({} : {ty})", local(id)).unwrap();
    }
    Ok(s)
}

#[derive(Clone, Default)]
struct Used {
    packets: BTreeSet<usize>,
    zero_tests: BTreeSet<usize>,
    definitions: BTreeSet<String>,
}

impl Used {
    fn include(&mut self, other: &Self) {
        self.packets.extend(&other.packets);
        self.zero_tests.extend(&other.zero_tests);
        self.definitions.extend(other.definitions.iter().cloned());
    }
}

struct Export<'a> {
    modules: Vec<&'a IrModule>,
    table: PacketsByFunction,
    active: BTreeSet<(usize, u32)>,
    done: BTreeMap<(usize, u32), Used>,
    used: Used,
    opening: Option<Vec<context::Slot>>,
    has_view32: bool,
    script: String,
}

impl<'a> Export<'a> {
    fn module(&self, name: &str) -> Result<usize> {
        self.modules
            .iter()
            .position(|m| m.name == name)
            .ok_or_else(|| format!("unknown module {name}"))
    }

    // Emit closed numeric names in dependency order. Public aliases
    // are separate from the terms that implement the program.
    fn function(&mut self, index: usize, f: &'a IrFunction) -> Result<String> {
        let key = (index, f.id.0);
        let name = format!("fn{index}_{}", f.id.0);
        if let Some(used) = self.done.get(&key) {
            self.used.include(used);
            return Ok(name);
        }
        if self.opening.is_some() {
            return Err("open caller reached an unmodeled dependency".into());
        }
        if !self.active.insert(key) {
            return Err("recursive caller".into());
        }
        let m = self.modules[index];
        if !f.ensures.is_empty()
            || !f.validated.is_empty()
            || f.facets.fail_sum.is_some()
            || f.params.iter().any(|p| {
                let d = &f.locals[p.0 as usize];
                d.mode != ParamMode::In
                    || d.is_project
                    || !matches!(d.ty, WORD | VIEW | VIEW32 | INDEX)
            })
        {
            return Err(format!(
                "unsupported signature or contracts for {}.{}",
                m.name, f.name
            ));
        }
        if !self.has_view32 && f.params.iter().any(|p| f.locals[p.0 as usize].ty == VIEW32) {
            self.script.push_str(include_str!("caller/views32.lean"));
            self.has_view32 = true;
        }
        // Save the parent's dependencies while visiting this function.
        let parent = std::mem::take(&mut self.used);
        let params = binders(m, f, &f.params)?;
        let ret = shape(m, f.ret_ty)?;
        let decl =
            format!("def {name} (run : Dispatch) (fuel : Nat){params} : Option ({ret}) := do\n");
        let packet = self.table.get(&key).cloned();
        let body = match packet {
            Some(Some(p)) if f.requires.is_empty() => self.packet(m, f, p)?,
            Some(_) => return Err(format!("unsupported selected packet {}", f.name)),
            None => body::emit(self, index, m, f, &name, None)?,
        };
        self.script.push_str(&decl);
        self.script.push_str(&body);
        self.active.remove(&key);
        self.done.insert(key, self.used.clone());
        self.used.include(&parent);
        Ok(name)
    }

    fn packet(&mut self, m: &IrModule, f: &IrFunction, binding: Binding) -> Result<String> {
        let Binding {
            slot,
            prefix,
            tag,
            packet: p,
        } = binding;
        let i = p.index;
        self.used.packets.insert(slot);
        let mut args = vec![];
        for &id in &f.params {
            let kind = match f.locals[id.0 as usize].ty {
                WORD => "scalar",
                VIEW => "view",
                VIEW32 => "view32",
                _ => return Err("expected u64, Slice[u32] or Slice[u64] packet input".into()),
            };
            args.push(format!(".{kind} {}", local(id)));
        }
        let n = match f.ret_ty {
            WORD => 1,
            Ty::Record(id) => m.record(id).fields.len(),
            _ => return Err("expected word results".into()),
        };
        let outputs = (0..n)
            .map(|j| format!("r{j}"))
            .collect::<Vec<_>>()
            .join(", ");
        let id = f.id.0;
        let Packet {
            layout,
            inputs,
            outputs: locations,
            ..
        } = p;
        writeln!(self.script, "example : {prefix}packet{i}_function = {id} ∧ {prefix}packet{i}.layout = {layout:?} ∧ {prefix}packet{i}.registers = {inputs:?} ∧ {prefix}packet{i}.outputs = {locations:?} := by exact ⟨rfl,rfl,rfl,rfl⟩").unwrap();
        // @ref LLP 0049.017.007#revision — the dependent pair checks
        // the same claim as the packet proof. Use its local recursion
        // budget for elaboration here too, even in a multi-module model.
        writeln!(
            self.script,
            "set_option maxRecDepth 4096 in\ndef block{slot} : Block := ⟨{prefix}packet{i}, {prefix}result{i}_{tag}⟩"
        )
        .unwrap();
        writeln!(
            self.script,
            "example : {prefix}packet{i}.arity = {n} ∧ {prefix}packet{i}.stores = none := by exact ⟨rfl, rfl⟩"
        )
        .unwrap();
        Ok(format!(
            "  match ← run block{slot} [{}] with\n  | [{outputs}] => pure ({outputs})\n  | _ => none\n",
            args.join(", ")
        ))
    }
}

pub(super) struct Model {
    pub script: String,
    pub roots: String,
    pub bindings: String,
    reports: Vec<String>,
}

struct Equations {
    model: Model,
    has_view32: bool,
    signatures: BTreeMap<String, compare::Root>,
}

fn equations(
    units: &[BoundModule<'_>],
    names: &str,
    packets: Vec<Packets>,
    graph: &str,
    side: Side,
    schedule: Option<&schedule::LoopSchedule>,
    open_calls: bool,
    shared_view32: bool,
) -> Result<Equations> {
    let (mut script, table, mut bindings) = providers::compose(units, packets, side)?;
    writeln!(script, "\n-- Graph BLAKE3 {graph}").unwrap();
    if side != Side::Live {
        script.push_str(include_str!("caller/support.lean"));
    }
    // The K loop may intentionally discard some of its exit slots.
    script.push_str("\nnamespace Laser.Machine.Caller\nset_option linter.unusedVariables false\n");
    if let Some(s) = schedule {
        script.push_str(include_str!("caller/schedule.lean"));
        if s.split.is_some() {
            script.push_str(include_str!("caller/partials.lean"));
        }
    }
    let scope = if side == Side::Live {
        script.push_str("namespace Live\n");
        "Live."
    } else {
        ""
    };
    let mut ex = Export {
        modules: units.iter().map(|u| u.module()).collect(),
        table,
        active: BTreeSet::new(),
        done: BTreeMap::new(),
        used: Used::default(),
        opening: None,
        has_view32: shared_view32,
        script,
    };
    let mut roots = vec![];
    let mut signatures = BTreeMap::new();
    let mut reports = vec![];
    for qualified in names.split(',') {
        let frozen = qualified.starts_with("ref.") && qualified.matches('.').count() == 2;
        if (side == Side::Frozen) != frozen {
            continue;
        }
        let name = if frozen { &qualified[4..] } else { qualified };
        let i = roots.len();
        let (module, function) = name.split_once('.').ok_or("expected module.function")?;
        let index = ex.module(module)?;
        let mut public = ex.modules[index]
            .functions
            .iter()
            .filter(|f| f.name == function && f.is_pub);
        let f = public
            .next()
            .filter(|f| f.export_abi)
            .ok_or_else(|| format!("expected public caller {name}"))?;
        if public.next().is_some() {
            return Err(format!("ambiguous public caller {name}"));
        }
        reports.push(format!("{scope}entry{i}_equivalent"));
        ex.used = Used::default();
        let target = ex.function(index, f)?;
        if ex.used.packets.is_empty() {
            return Err(format!("no selected block reachable from {name}"));
        }
        // Internal identifiers stay numeric. Only these optional aliases
        // use validated ASCII names, with one prefix per component.
        let alias = reference::alias(side, module, function)?;
        let entry = format!("{scope}entry{i}");
        let root = compare::Root {
            entry: entry.clone(),
            body: format!("{scope}{target}"),
            fold_packet: if ex.used.packets.len() == 1 && schedule.is_some_and(|s| s.root == name) {
                ex.table.iter().find_map(|(&(mi, id), binding)| {
                    let slot = binding.as_ref()?.slot;
                    ex.used
                        .packets
                        .contains(&slot)
                        .then(|| (slot, format!("{scope}fn{mi}_{id}")))
                })
            } else {
                None
            },
            scheduled: schedule.is_some_and(|s| s.root == name),
            reductions: reductions::reachable(&ex, scope),
            observations: observation::reachable(&ex, scope),
            side,
            alias: alias.clone(),
            inputs: f
                .params
                .iter()
                .map(|id| f.locals[id.0 as usize].ty)
                .collect(),
            result: f.ret_ty,
            definitions: ex
                .used
                .definitions
                .iter()
                .map(|n| format!("{scope}{n}"))
                .collect(),
        };
        if signatures.insert(qualified.to_owned(), root).is_some() {
            return Err(format!("duplicate caller {qualified}"));
        }
        let used: Vec<_> = ex.used.packets.iter().copied().collect();
        // A selected leaf has no ordinary wrapper to check the
        // external view length. Keep internal packet calls folded.
        let guards = body::domain(f);
        if ex.table.contains_key(&(index, f.id.0)) && !guards.is_empty() {
            let params = binders(ex.modules[index], f, &f.params)?;
            let args = f
                .params
                .iter()
                .copied()
                .map(local)
                .collect::<Vec<_>>()
                .join(" ");
            let ret = shape(ex.modules[index], f.ret_ty)?;
            writeln!(ex.script,"def entry{i} (run : Dispatch) (fuel : Nat){params} : Option ({ret}) := do\n{guards}  {target} run fuel {args}").unwrap();
        } else {
            writeln!(ex.script, "def entry{i} := {target}").unwrap();
        }
        writeln!(ex.script,"theorem entry{i}_equivalent : entry{i} (applyBlock machine) = entry{i} (applyBlock portable) := transfer entry{i}").unwrap();
        if let Some(s) = schedule.filter(|s| s.root == name) {
            schedule::emit(
                &mut ex,
                index,
                f,
                &target,
                s,
                i,
                scope,
                &mut bindings,
                &mut reports,
            )?;
        }
        let context = if open_calls {
            context::emit(&mut ex, index, f, i, scope, &mut reports)?
        } else {
            String::new()
        };
        let public = alias
            .map(|a| format!(r#","public":{}"#, jstr(&a)))
            .unwrap_or_default();
        roots.push(format!(
            r#"{{"name":{},"id":{},"entry":"{entry}","body":"{scope}{target}","packets":{used:?}{public}{context}}}"#,
            jstr(name),
            f.id.0
        ));
    }
    if roots.is_empty() {
        return Err("expected both live and reference callers".into());
    }
    if side == Side::Live {
        ex.script.push_str("end Live\n");
    }
    for root in signatures.values() {
        if let Some(alias) = &root.alias {
            writeln!(
                ex.script,
                "abbrev {alias} := {} (applyBlock machine)",
                root.entry
            )
            .unwrap();
        }
    }
    ex.script.push_str("end Laser.Machine.Caller\n");
    Ok(Equations {
        has_view32: ex.has_view32,
        signatures,
        model: Model {
            script: ex.script,
            roots: format!("[{}]", roots.join(",")),
            bindings,
            reports,
        },
    })
}

// Only replay the compiler's closed terms, never an author-supplied
// proof. A successful replay establishes substitution, even for a
// caller whose portable result is wrong or always fails.
pub(super) fn replay(model: &Model, file: &std::path::Path) -> Result<()> {
    use std::io::{Seek, Write};
    let mut input = std::fs::File::options()
        .create_new(true)
        .read(true)
        .write(true)
        .open(file)
        .map_err(super::io)?;
    input
        .write_all(model.script.as_bytes())
        .map_err(super::io)?;
    input.rewind().map_err(super::io)?;
    let mut cmd = std::process::Command::new("lean");
    cmd.env("ELAN_TOOLCHAIN", PIN.trim())
        .args(["-j2", "-M", "2048", "-DwarningAsError=true", "--stdin"])
        .stdin(input);
    let report = laser_verify::lean_mask::bounded_replay(
        &mut cmd,
        &file.with_extension("report"),
        65536,
        45,
    )
    .map_err(|e| format!("--emit-caller: Lean rejected generated equations: {e}"))?;
    let compact = report.replace(",\n ", ", ");
    let mut lines = compact.lines().rev();
    for theorem in model.reports.iter().rev() {
        let name = format!("'Laser.Machine.Caller.{theorem}' ");
        let line = lines
            .next()
            .and_then(|s| s.strip_prefix(&name))
            .ok_or("missing caller theorem")?;
        if line != "does not depend on any axioms"
            && !line
                .strip_prefix("depends on axioms: [")
                .and_then(|s| s.strip_suffix(']'))
                .is_some_and(|s| {
                    s.split(", ")
                        .all(|a| matches!(a, "propext" | "Quot.sound" | "Classical.choice"))
                })
        {
            return Err("unexpected caller proof report".into());
        }
    }
    Ok(())
}
