//! @ref LLP 0049.012.006#revision — suggest a common portable helper
//! for a comparison. The hint is never substituted into either program.
use super::{BTreeMap, BTreeSet, Export, Model, jstr};
use std::fmt::Write;

#[derive(Clone, Ord, PartialOrd, Eq, PartialEq)]
struct Key {
    layout: Vec<(u8, u8)>,
    terms: laser_emit_c::ReductionKey,
}

#[derive(Clone)]
struct Leaf {
    name: String,
    function: String,
    block: String,
    expression: String,
}

pub(super) struct Leaves(BTreeMap<Key, Vec<Leaf>>);

pub(super) fn reachable(ex: &Export<'_>, scope: &str) -> Leaves {
    let mut leaves = BTreeMap::<Key, Vec<Leaf>>::new();
    for (&(index, id), binding) in &ex.table {
        let Some(b) = binding else { continue };
        if !ex.used.packets.contains(&b.slot) {
            continue;
        }
        let Some((terms, expression)) = &b.packet.reduction else {
            continue;
        };
        let m = ex.modules[index];
        let Some(f) = m.functions.iter().find(|f| f.id.0 == id) else {
            continue;
        };
        let key = Key {
            layout: b.packet.layout.clone(),
            terms: terms.clone(),
        };
        leaves.entry(key).or_default().push(Leaf {
            name: format!("{}.{}", m.name, f.name),
            function: format!("{scope}fn{index}_{id}"),
            block: format!("{scope}block{}", b.slot),
            expression: expression.clone(),
        });
    }
    Leaves(leaves)
}

#[derive(Default)]
pub(super) struct Proofs {
    representatives: BTreeMap<Key, Leaf>,
    names: BTreeMap<String, String>,
    receipts: Vec<String>,
    limited: bool,
}

fn identical(xs: &[Leaf], ys: &[Leaf]) -> bool {
    fn expressions(leaves: &[Leaf]) -> BTreeSet<(&str, &str)> {
        leaves
            .iter()
            .map(|x| (x.name.as_str(), x.expression.as_str()))
            .collect::<BTreeSet<_>>()
    }
    expressions(xs) == expressions(ys)
}

impl Proofs {
    pub fn emit(&mut self, model: &mut Model, left: &Leaves, right: &Leaves, defs: &mut String) {
        for (key, xs) in &left.0 {
            let Some(ys) = right.0.get(key) else { continue };
            if identical(xs, ys)
                || xs
                    .iter()
                    .chain(ys)
                    .all(|x| x.expression == ys[0].expression)
            {
                continue;
            }
            // Prefer the reference side. Use one direction of rewriting
            // even when a leaf participates in several comparisons.
            let dest = self
                .representatives
                .entry(key.clone())
                .or_insert_with(|| ys[0].clone());
            let mut seen = BTreeSet::new();
            for src in xs.iter().chain(ys) {
                if src.expression == dest.expression || !seen.insert(&src.function) {
                    continue;
                }
                if let Some(name) = self.names.get(&src.function) {
                    write!(defs, "{name},").unwrap();
                    continue;
                }
                if self.names.len() >= 64 {
                    self.limited = true;
                    continue;
                }
                if self.names.is_empty() {
                    model.script.push_str(include_str!("bridge.lean"));
                }
                let name = format!("reduction{}", self.names.len());
                let args = (0..key.layout.len())
                    .map(|j| format!(" arg{j}"))
                    .collect::<String>();
                let proof = include_str!("reduction.lean.in")
                    .replace("@L@", &src.function)
                    .replace("@R@", &dest.function)
                    .replace("@BL@", &src.block)
                    .replace("@BR@", &dest.block)
                    .replace("@ARGS@", &args)
                    .replace("@NAME@", &name);
                model.script.push_str(&proof);
                write!(defs, "{name},").unwrap();
                self.receipts.push(format!(
                    r#"{{"left":{},"right":{},"blocks":["{}","{}"],"theorem":"{name}","scope":"portable_dispatch","operators":{:?}}}"#,
                    jstr(&src.name), jstr(&dest.name), src.block, dest.block, key.terms.operators()
                ));
                self.names.insert(src.function.clone(), name.clone());
                model.reports.push(name);
            }
        }
    }

    pub fn record(self, model: &mut Model) {
        if self.limited {
            model.bindings.push_str(r#""reduction_limit":64,"#);
        }
        if !self.receipts.is_empty() {
            write!(
                model.bindings,
                r#""reductions":[{}],"#,
                self.receipts.join(",")
            )
            .unwrap();
        }
    }
}

#[test]
fn reordered_unchanged_helpers_need_no_rewrites() {
    let leaf = |name: &str, expr: &str| Leaf {
        name: name.into(),
        expression: expr.into(),
        block: String::new(),
        function: String::new(),
    };
    let a = leaf("m.a", "adjacent");
    let b = leaf("m.b", "cross");
    let original = [a.clone(), b.clone()];
    assert!(identical(&original, &[b.clone(), a]));
    assert!(!identical(&original, &[b, leaf("m.a", "cross")]));
}
