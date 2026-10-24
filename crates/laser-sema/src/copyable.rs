//! The copy policy shared by the checker and Pilot.
use crate::{
    infer::substitute,
    tables::{DefId, DefKind, Tables},
    types::Ty,
};
use laser_syntax::ast::Form;
use std::collections::BTreeSet;

// @ref LLP 0007#checker-policy-decisions-taken-during-integration--2026-10-21 — P1/P2/P8 apply at every read and argument
pub fn is_copyable(tables: &Tables, ty: &Ty) -> bool {
    copyable_inner(tables, ty, &mut BTreeSet::new())
}
fn copyable_inner(tables: &Tables, t: &Ty, seen: &mut BTreeSet<DefId>) -> bool {
    match t {
        Ty::Bool
        | Ty::Int(_)
        | Ty::Float(_)
        | Ty::Str
        | Ty::Bytes
        | Ty::Unit
        | Ty::Never
        | Ty::Error
        | Ty::Fn { .. } => true,
        Ty::Tuple(ts) => ts.iter().all(|t| copyable_inner(tables, t, seen)),
        Ty::Adt { def, args } => {
            let info = tables.def(*def);
            if let Some(inner) = tables.newtype_inners.get(def) {
                if !seen.insert(*def) {
                    return false;
                }
                let vars = tables
                    .generics
                    .get(def)
                    .into_iter()
                    .flatten()
                    .copied()
                    .zip(args.iter().cloned())
                    .collect();
                let good = copyable_inner(tables, &substitute(inner, &vars), seen);
                seen.remove(def);
                return good;
            }
            if info.kind == DefKind::Resource {
                return false;
            }
            if matches!(info.form, Some(Form::Object | Form::Frozen))
                || matches!(
                    info.name.as_str(),
                    "Slice"
                        | "Handle"
                        | "Range"
                        | "Caps"
                        | "Clock"
                        | "Net"
                        | "Console"
                        | "Random"
                        | "Env"
                        | "Args"
                        | "Fs"
                        | "Dir"
                        | "HttpClient"
                )
            {
                return true;
            }
            if !matches!(info.kind, DefKind::Record | DefKind::Enum) || !seen.insert(*def) {
                return false;
            }
            let vars = tables
                .generics
                .get(def)
                .into_iter()
                .flatten()
                .copied()
                .zip(args.iter().cloned())
                .collect();
            let good = tables
                .fields
                .get(def)
                .into_iter()
                .flatten()
                .all(|(_, t)| copyable_inner(tables, &substitute(t, &vars), seen))
                && tables
                    .variants
                    .get(def)
                    .into_iter()
                    .flatten()
                    .all(|(_, ts)| {
                        ts.iter()
                            .all(|t| copyable_inner(tables, &substitute(t, &vars), seen))
                    });
            seen.remove(def);
            good
        }
        Ty::Region { .. } | Ty::View { .. } => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_core::{FileId, diag::Diagnostics};

    #[test]
    fn copy_policy_substitutes_members_and_checks_every_variant() {
        let source = r#"
value type Pair<T> = { first: T, rest: (i53, string) }
enum Copy { Empty, Pair(Pair<bool>) }
enum Move { Empty, Rows(List<i53>) }
object type Object = { rows: List<i53> }
frozen type Immutable = { rows: List<i53> }
fn cases(
    a: Pair<bool>, b: Pair<List<i53>>, c: Copy, d: Move,
    e: Object, f: Immutable, g: Frozen<List<i53>>, h: Handle<Scope>,
    i: Caps, j: fn(List<i53>) -> (), k: (i53, bytes), l: (i53, List<i53>),
    m: List<i53>, n: Map<string, i53>, o: Set<i53>, p: Future<i53>,
    q: Scope, r: Task<i53>, s: Option<i53>, t: Option<List<i53>>,
    u: Result<i53, string>, v: Result<i53, List<i53>>, w: Range<i53>
) todo
"#;
        let mut diags = Diagnostics::new();
        let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diags);
        let tables = crate::check_package(&[file], &mut diags);
        assert!(!diags.has_errors(), "{:?}", diags.items);
        let def = tables.defs.iter().position(|d| d.name == "cases").unwrap();
        let sig = &tables.fn_sigs[&DefId(def as u32)];
        let expected = [
            true, false, true, false, true, true, true, true, true, true, true, false, false,
            false, false, false, false, false, true, false, true, false, true,
        ];
        assert_eq!(sig.params.len(), expected.len());
        for ((def, _, ty), expected) in sig.params.iter().zip(expected) {
            assert_eq!(
                is_copyable(&tables, ty),
                expected,
                "{}",
                tables.def(*def).name
            );
        }
    }
}
