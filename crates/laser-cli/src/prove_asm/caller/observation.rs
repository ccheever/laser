//! @ref LLP 0049.012.007#revision — a zero test may erase a difference
//! between two results. Only an equality of entire branches is offered
//! to the caller proof. Never offer a rewrite of the bound word.
use super::{BTreeMap, BTreeSet, Export, LocalId, Model, WORD, jstr};
use laser_emit_c::ZeroInputs;
use laser_ir::{IrStmt as S, PureExpr as E};
use laser_syntax::BinOp;
use std::fmt::Write;

// A search hint only. The generated Lean continuation, including all
// remaining uses, still has to match the branch theorem at each site.
pub(super) fn follows(mut id: LocalId, rest: &[S]) -> bool {
    for stmt in rest {
        match stmt {
            S::Let {
                dst,
                value: E::Local(src, WORD, _),
                ..
            } if *src == id => id = *dst,
            S::If {
                cond:
                    E::Binary {
                        op: BinOp::Eq | BinOp::Ne,
                        lhs,
                        rhs,
                        ..
                    },
                ..
            } => {
                return matches!((&**lhs, &**rhs),
                    (E::Int(0, WORD, _), E::Local(i, WORD, _)) |
                    (E::Local(i, WORD, _), E::Int(0, WORD, _)) if *i == id);
            }
            _ => return false,
        }
    }
    false
}

#[derive(Clone, Ord, PartialOrd, Eq, PartialEq)]
struct Key {
    layout: Vec<(u8, u8)>,
    inputs: ZeroInputs,
}

#[derive(Clone)]
struct Leaf {
    name: String,
    function: String,
    block: String,
    totals: usize,
    expression: String,
}

pub(super) struct Leaves(BTreeMap<Key, Vec<Leaf>>);

pub(super) fn reachable(ex: &Export<'_>, scope: &str) -> Leaves {
    let mut leaves = BTreeMap::<Key, Vec<Leaf>>::new();
    for (&(index, id), binding) in &ex.table {
        let Some(b) = binding else { continue };
        if !ex.used.zero_tests.contains(&b.slot) {
            continue;
        }
        let Some(zero) = &b.packet.zero else { continue };
        let m = ex.modules[index];
        let Some(f) = m.functions.iter().find(|f| f.id.0 == id) else {
            continue;
        };
        let key = Key {
            layout: b.packet.layout.clone(),
            inputs: zero.inputs.clone(),
        };
        leaves.entry(key).or_default().push(Leaf {
            name: format!("{}.{}", m.name, f.name),
            function: format!("{scope}fn{index}_{id}"),
            block: format!("{scope}block{}", b.slot),
            totals: zero.totals,
            expression: zero.expression.clone(),
        });
    }
    Leaves(leaves)
}

fn theorem(name: &str, key: &Key, src: &Leaf, dest: &Leaf) -> String {
    let mut binders = Vec::new();
    let mut args = Vec::new();
    let mut inputs = Vec::new();
    for (j, &(unit, _)) in key.layout.iter().enumerate() {
        let (ty, kind) = if unit == 0 {
            ("Word", "scalar")
        } else if unit == 4 {
            ("List (BitVec 32)", "view32")
        } else {
            ("List Word", "view")
        };
        binders.push(format!("(x{j} : {ty})"));
        args.push(format!("x{j}"));
        inputs.push(format!(".{kind} x{j}"));
    }
    include_str!("zero.lean.in")
        .replace("@NAME@", name)
        .replace("@L@", &src.function)
        .replace("@R@", &dest.function)
        .replace("@BL@", &src.block)
        .replace("@BR@", &dest.block)
        .replace("@BINDERS@", &binders.join(" "))
        .replace("@ARGS@", &args.join(" "))
        .replace("@INPUTS@", &inputs.join(", "))
}

#[derive(Default)]
pub(super) struct Proofs {
    representatives: BTreeMap<Key, Leaf>,
    names: BTreeMap<String, String>,
    receipts: Vec<String>,
    limited: bool,
}

fn identical(xs: &[Leaf], ys: &[Leaf]) -> bool {
    fn bodies(leaves: &[Leaf]) -> BTreeSet<(&str, &str)> {
        leaves
            .iter()
            .map(|x| (x.name.as_str(), x.expression.as_str()))
            .collect()
    }
    bodies(xs) == bodies(ys)
}

impl Proofs {
    pub fn emit(&mut self, model: &mut Model, left: &Leaves, right: &Leaves) -> String {
        let mut defs = String::new();
        for (key, xs) in &left.0 {
            let Some(ys) = right.0.get(key) else { continue };
            let all = || xs.iter().chain(ys);
            if identical(xs, ys)
                || all().all(|x| x.totals == 0)
                || all().all(|x| x.expression == ys[0].expression)
            {
                continue;
            }
            // Direct all comparisons in this class to one representative
            // so no symmetric or cyclic rules enter the simplifier.
            let dest = self
                .representatives
                .entry(key.clone())
                .or_insert_with(|| ys[0].clone());
            let mut seen = BTreeSet::new();
            for src in all() {
                if src.function == dest.function || !seen.insert(&src.function) {
                    continue;
                }
                if let Some(name) = self.names.get(&src.function) {
                    write!(defs, "{name},").unwrap();
                    continue;
                }
                if self.names.len() == 32 {
                    self.limited = true;
                    continue;
                }
                if self.names.is_empty() {
                    model.script.push_str(include_str!("observation.lean"));
                }
                let name = format!("zeroTest{}", self.names.len());
                model.script.push_str(&theorem(&name, key, src, dest));
                write!(defs, "{name},").unwrap();
                self.receipts.push(format!(
                    r#"{{"left":{},"right":{},"blocks":["{}","{}"],"theorem":"{name}","scope":"zero_branch","raw_equality":false}}"#,
                    jstr(&src.name), jstr(&dest.name), src.block, dest.block
                ));
                model.reports.push(name.clone());
                self.names.insert(src.function.clone(), name);
            }
        }
        defs
    }

    pub fn record(self, model: &mut Model) {
        if self.limited {
            model.bindings.push_str(r#""observation_limit":32,"#);
        }
        if !self.receipts.is_empty() {
            write!(
                model.bindings,
                r#""observations":[{}],"#,
                self.receipts.join(",")
            )
            .unwrap();
        }
    }
}
