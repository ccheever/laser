//! Resolve omitted record forms before canonical printing.
//! @ref LLP 0001.018#32-lexical-structure-and-grammar — decision 36

use crate::ast::*;

/// Write the file profile's default on every unmarked record, including members.
/// Parsing deliberately retains omissions so checking can apply its own default.
pub fn assign_forms(file: &mut File) -> usize {
    let systems = file.profile.as_ref().is_some_and(|profile| {
        profile.name.name == "profile"
            && profile
                .args
                .iter()
                .any(|arg| matches!(arg, AttrArg::Ident(name) if name.name == "systems"))
    });
    let default = if systems { Form::Value } else { Form::Object };
    file.items.iter_mut().map(|i| assign_item(i, default)).sum()
}

fn assign_item(item: &mut Item, default: Form) -> usize {
    match &mut item.kind {
        ItemKind::Type(t) if t.form.is_none() && matches!(t.def, TypeDef::Record(_)) => {
            t.form = Some(default);
            1
        }
        ItemKind::Impl(i) => i
            .items
            .iter_mut()
            .map(|member| match member {
                ImplItem::Fn(i) | ImplItem::Type(i) => assign_item(i, default),
                ImplItem::AssocType(..) => 0,
            })
            .sum(),
        ItemKind::Trait(t) => t
            .items
            .iter_mut()
            .map(|member| match member {
                TraitItem::Fn(i) | TraitItem::Type(i) => assign_item(i, default),
                TraitItem::AssocType(..) => 0,
            })
            .sum(),
        ItemKind::Resource(r) => r
            .signatures
            .iter_mut()
            .map(|i| assign_item(i, default))
            .sum(),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_file, print_file};
    use laser_core::{FileId, diag::Diagnostics};

    fn parse(source: &str) -> File {
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), source, 0, &mut d);
        assert!(!d.has_errors(), "{d:?}");
        file
    }

    #[test]
    fn profiles_assign_only_unmarked_records_and_are_idempotent() {
        let source = "type R = { n: i53 }\nvalue type V = { n: i53 }\nobject type O = {}\nfrozen type F = {}\ntype Alias = R\ntype New = i53 as newtype\ntype Refined = i53 where self > 0\ntype Opaque\nimpl R { type Nested = {} }\ntrait T { type Nested = {} }\n";
        for (header, spelling) in [
            ("", "object"),
            ("#[profile(portable)]\n", "object"),
            ("#[profile(systems)]\n", "value"),
        ] {
            let mut file = parse(&format!("{header}{source}"));
            let ItemKind::Type(t) = &file.items[0].kind else {
                panic!()
            };
            assert_eq!(t.form, None);
            assert_eq!(assign_forms(&mut file), 3);
            let printed = print_file(&file);
            assert!(printed.contains(&format!("{spelling} type R =")));
            assert!(printed.contains(&format!("{spelling} type Nested =")));
            for unchanged in [
                "value type V",
                "object type O",
                "frozen type F",
                "type Alias = R",
                "type New = i53 as newtype",
                "type Refined = i53 where (self > 0)",
                "type Opaque",
            ] {
                assert!(printed.contains(unchanged), "{printed}");
            }
            for item in &file.items[4..8] {
                let ItemKind::Type(t) = &item.kind else {
                    panic!()
                };
                assert_eq!(t.form, None);
            }
            assert_eq!(assign_forms(&mut file), 0);
            assert_eq!(print_file(&file), printed);
            let mut again = parse(&printed);
            assert_eq!(assign_forms(&mut again), 0);
            assert_eq!(print_file(&again), printed);
        }
    }

    #[test]
    fn prelude_has_no_unmarked_records_and_roundtrips() {
        let mut file = parse(include_str!("../../../std/prelude.lsr"));
        assert!(
            file.items.iter().any(
                |i| matches!(&i.kind, ItemKind::Type(t) if matches!(t.def, TypeDef::Record(_)))
            )
        );
        assert_eq!(assign_forms(&mut file), 0);
        let printed = print_file(&file);
        let mut again = parse(&printed);
        assert_eq!(assign_forms(&mut again), 0);
        assert_eq!(print_file(&again), printed);
    }
}
