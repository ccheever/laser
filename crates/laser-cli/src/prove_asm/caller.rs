//! @ref LLP 0049.012.002#revision — optional caller equations for
//! independent proofs. These terms never authorize check removal.
use super::{BoundModule, ProvedAssembly, jstr};
use laser_ir::{IrFunction, IrModule, LocalId, ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

mod body;
mod compare;
mod providers;
use providers::{Binding, PacketsByFunction};

type Result<T> = std::result::Result<T, String>;
const WORD: Ty = Ty::Scalar(ScalarTy::U64);
const INDEX: Ty = Ty::Scalar(ScalarTy::U32);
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
    range: std::ops::Range<usize>,
    reverse: bool,
    blocks: Vec<(String, Option<Packet>)>,
}

#[derive(Clone)]
struct Packet {
    index: usize,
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
            range: p.packet_range(),
            reverse: p.selections().iter().any(|s| s.reverse.is_some()),
            script: p.script().into(),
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
    definitions: BTreeSet<String>,
}

impl Used {
    fn include(&mut self, other: &Self) {
        self.packets.extend(&other.packets);
        self.definitions.extend(other.definitions.iter().cloned());
    }
}

struct Export<'a> {
    modules: Vec<&'a IrModule>,
    table: PacketsByFunction,
    active: BTreeSet<(usize, u32)>,
    done: BTreeMap<(usize, u32), Used>,
    used: Used,
    script: String,
}

impl<'a> Export<'a> {
    fn module(&self, name: &str) -> Result<usize> {
        self.modules
            .iter()
            .position(|m| m.name == name)
            .ok_or_else(|| format!("unknown module {name}"))
    }

    // Emit closed numeric names in dependency order. No source spelling
    // becomes part of a Lean identifier, string literal or comment.
    fn function(&mut self, index: usize, f: &'a IrFunction) -> Result<String> {
        let key = (index, f.id.0);
        let name = format!("fn{index}_{}", f.id.0);
        if let Some(used) = self.done.get(&key) {
            self.used.include(used);
            return Ok(name);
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
                d.mode != ParamMode::In || d.is_project || !matches!(d.ty, WORD | VIEW | INDEX)
            })
        {
            return Err(format!(
                "unsupported signature or contracts for {}.{}",
                m.name, f.name
            ));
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
            None => body::emit(self, index, m, f, &name)?,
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
                _ => return Err("expected u64 or Slice[u64] packet input".into()),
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
        writeln!(
            self.script,
            "def block{slot} : Block := ⟨{prefix}packet{i}, {prefix}result{i}_{tag}⟩"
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

pub(super) fn export(
    units: &[BoundModule<'_>],
    names: &str,
    comparisons: Option<&str>,
    packets: Vec<Packets>,
    graph: &str,
) -> Result<Model> {
    let (mut script, table, mut bindings) = providers::compose(units, packets)?;
    writeln!(script, "\n-- Graph BLAKE3 {graph}").unwrap();
    script.push_str(include_str!("caller/support.lean"));
    // The K loop may intentionally discard some of its exit slots.
    script.push_str("\nnamespace Laser.Machine.Caller\nset_option linter.unusedVariables false\n");
    let mut ex = Export {
        modules: units.iter().map(|u| u.module()).collect(),
        table,
        active: BTreeSet::new(),
        done: BTreeMap::new(),
        used: Used::default(),
        script,
    };
    let mut roots = vec![];
    let mut signatures = BTreeMap::new();
    let mut reports = vec![];
    for (i, name) in names.split(',').enumerate() {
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
        reports.push(format!("entry{i}_equivalent"));
        ex.used = Used::default();
        let target = ex.function(index, f)?;
        if ex.used.packets.is_empty() {
            return Err(format!("no selected block reachable from {name}"));
        }
        if comparisons.is_some() {
            signatures.insert(
                name,
                compare::Root {
                    index: i,
                    function: f,
                    definitions: std::mem::take(&mut ex.used.definitions),
                },
            );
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
        writeln!(ex.script, "#print axioms entry{i}_equivalent").unwrap();
        roots.push(format!(
            r#"{{"name":{},"id":{},"entry":"entry{i}","body":"{target}","packets":{used:?}}}"#,
            jstr(name),
            f.id.0
        ));
    }
    if let Some(pairs) = comparisons {
        bindings.push_str(&compare::emit(&mut ex, &signatures, pairs, &mut reports)?);
    }
    ex.script.push_str("end Laser.Machine.Caller\n");
    Ok(Model {
        script: ex.script,
        roots: format!("[{}]", roots.join(",")),
        bindings,
        reports,
    })
}

// Only replay the compiler's closed terms, never an author-supplied
// proof. A successful replay establishes substitution, even for a
// caller whose portable result is wrong or always fails.
pub(super) fn replay(model: &Model, file: &std::path::Path) -> Result<()> {
    const PIN: &str = include_str!("../../../../lean/LaserCheck/lean-toolchain");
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
