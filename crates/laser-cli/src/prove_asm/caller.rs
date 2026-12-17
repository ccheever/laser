//! @ref LLP 0049.012.002#revision — optional caller equations for
//! independent proofs. These terms never authorize check removal.
use super::{BoundModule, ProvedAssembly, jstr};
use laser_ir::{IrFunction, IrModule, LocalId, ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

mod body;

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
    blocks: BTreeMap<String, Option<Packet>>,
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

struct Export<'a> {
    modules: Vec<&'a IrModule>,
    table: Packets,
    active: BTreeSet<(usize, u32)>,
    done: BTreeMap<(usize, u32), BTreeSet<usize>>,
    used: BTreeSet<usize>,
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
            self.used.extend(used);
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
        let packet = (m.name == self.table.module)
            .then(|| self.table.blocks.get(&f.name))
            .flatten()
            .cloned();
        let body = match packet {
            Some(Some(p)) if f.requires.is_empty() => self.packet(m, f, p)?,
            Some(_) => return Err(format!("unsupported selected packet {}", f.name)),
            None => body::emit(self, index, m, f, &name)?,
        };
        self.script.push_str(&decl);
        self.script.push_str(&body);
        self.active.remove(&key);
        self.done.insert(key, self.used.clone());
        self.used.extend(parent);
        Ok(name)
    }

    fn packet(&mut self, m: &IrModule, f: &IrFunction, p: Packet) -> Result<String> {
        let i = p.index;
        self.used.insert(i);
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
        let tag = &self.table.tag;
        let id = f.id.0;
        let Packet {
            layout,
            inputs,
            outputs: locations,
            ..
        } = p;
        writeln!(self.script, "example : packet{i}_function = {id} ∧ packet{i}.layout = {layout:?} ∧ packet{i}.registers = {inputs:?} ∧ packet{i}.outputs = {locations:?} := by exact ⟨rfl,rfl,rfl,rfl⟩").unwrap();
        writeln!(
            self.script,
            "def block{i} : Block := ⟨packet{i}, result{i}_{tag}⟩"
        )
        .unwrap();
        writeln!(
            self.script,
            "example : packet{i}.arity = {n} ∧ packet{i}.stores = none := by exact ⟨rfl, rfl⟩"
        )
        .unwrap();
        Ok(format!(
            "  match ← run block{i} [{}] with\n  | [{outputs}] => pure ({outputs})\n  | _ => none\n",
            args.join(", ")
        ))
    }
}

pub(super) fn export(
    units: &[BoundModule<'_>],
    names: &str,
    mut table: Packets,
    graph: &str,
) -> Result<(String, String)> {
    let mut script = std::mem::take(&mut table.script);
    writeln!(script, "\n-- Graph BLAKE3 {graph}").unwrap();
    script.push_str(include_str!("caller/support.lean"));
    // The K loop may intentionally discard some of its exit slots.
    script.push_str("\nnamespace Laser.Machine.Caller\nset_option linter.unusedVariables false\n");
    let mut ex = Export {
        modules: units.iter().map(|u| u.module()).collect(),
        table,
        active: BTreeSet::new(),
        done: BTreeMap::new(),
        used: BTreeSet::new(),
        script,
    };
    let mut roots = vec![];
    for (i, name) in names.split(',').enumerate() {
        let (module, function) = name.split_once('.').ok_or("expected module.function")?;
        let index = ex.module(module)?;
        let f = ex.modules[index]
            .functions
            .iter()
            .find(|f| f.name == function && f.is_pub && f.export_abi)
            .ok_or_else(|| format!("expected public caller {name}"))?;
        ex.used.clear();
        let target = ex.function(index, f)?;
        if ex.used.is_empty() {
            return Err(format!("no selected block reachable from {name}"));
        }
        let used: Vec<_> = ex.used.iter().copied().collect();
        writeln!(ex.script, "def entry{i} := {target}").unwrap();
        writeln!(ex.script,"theorem entry{i}_equivalent : entry{i} (applyBlock machine) = entry{i} (applyBlock portable) := transfer entry{i}").unwrap();
        writeln!(ex.script, "#print axioms entry{i}_equivalent").unwrap();
        roots.push(format!(
            r#"{{"name":{},"id":{},"entry":"entry{i}","body":"{target}","packets":{used:?}}}"#,
            jstr(name),
            f.id.0
        ));
    }
    ex.script.push_str("end Laser.Machine.Caller\n");
    Ok((ex.script, format!("[{}]", roots.join(","))))
}

// Only replay the compiler's closed terms, never an author-supplied
// proof. A successful replay establishes substitution, even for a
// caller whose portable result is wrong or always fails.
pub(super) fn replay(script: &str, file: &std::path::Path, entries: usize) -> Result<()> {
    const PIN: &str = include_str!("../../../../lean/LaserCheck/lean-toolchain");
    use std::io::{Seek, Write};
    let mut input = std::fs::File::options()
        .create_new(true)
        .read(true)
        .write(true)
        .open(file)
        .map_err(super::io)?;
    input.write_all(script.as_bytes()).map_err(super::io)?;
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
    for i in (0..entries).rev() {
        let name = format!("'Laser.Machine.Caller.entry{i}_equivalent' ");
        let line = lines
            .next()
            .and_then(|s| s.strip_prefix(&name))
            .ok_or("missing caller substitution theorem")?;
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
