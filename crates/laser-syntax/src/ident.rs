//! Stable item identities, independent of source spans and parse-local node ids.
//! @ref LLP 0001.002#32-stable-identities-and-layout — preserve existing identities

use crate::ast::*;
use crate::parser::nodes;
use crate::printer::{path_text, type_text};
use laser_core::{NodeId, Span, sha256::sha256_hex};
use std::collections::{BTreeMap, BTreeSet};

/// Add missing ids, using zero-based ordinals among equal kind/name pairs.
/// Member names are qualified by their container; unnamed items use their
/// canonical impl header, import module, or test name as the identity name.
/// Existing attributes and node ids are preserved. New nodes use ids above the
/// existing maximum, so callers should reparse before building new sema tables.
pub fn assign_ids(file: &mut File, seed: &str) -> usize {
    let mut taken = BTreeSet::new();
    for item in &file.items {
        visit_ids(item, &mut |_, id| {
            taken.insert(id.to_owned());
        });
    }
    let mut next = 0;
    nodes::file(file, &mut |id| {
        if *id != NodeId::DUMMY {
            next = next.max(id.0 + 1);
        }
    });
    let mut state = Assignment {
        seed,
        next,
        ordinals: BTreeMap::new(),
        taken,
        added: 0,
    };
    for item in &mut file.items {
        state.item(item, "");
    }
    state.added
}

struct Assignment<'a> {
    seed: &'a str,
    next: u32,
    ordinals: BTreeMap<(String, String), usize>,
    taken: BTreeSet<String>,
    added: usize,
}

impl Assignment<'_> {
    fn node(&mut self) -> NodeId {
        let id = NodeId(self.next);
        self.next += 1;
        id
    }
    fn item(&mut self, item: &mut Item, scope: &str) {
        let (kind, local) = item_key(item);
        let name = if scope.is_empty() {
            local
        } else {
            format!("{scope}.{local}")
        };
        let ordinal = self
            .ordinals
            .entry((kind.into(), name.clone()))
            .or_default();
        let input = format!("{}\0{kind}\0{name}\0{ordinal}", self.seed);
        *ordinal += 1;
        if item.attr("id").is_none() {
            let mut id = sha256_hex(input.as_bytes())[..12].to_string();
            let mut retry = 0;
            // Renames retain their old identity, which can equal a new item's
            // initial candidate. Reserve every existing id before assigning any.
            while !self.taken.insert(id.clone()) {
                retry += 1;
                id = sha256_hex(format!("{input}\0{retry}").as_bytes())[..12].to_string();
            }
            let span = Span::new(item.span.file, item.span.start, item.span.start);
            item.attrs.insert(
                0,
                Attr {
                    id: self.node(),
                    span,
                    name: Ident {
                        id: self.node(),
                        span,
                        name: "id".into(),
                    },
                    args: vec![AttrArg::Str(span, id)],
                },
            );
            self.added += 1;
        }
        match &mut item.kind {
            ItemKind::Impl(i) => {
                for member in &mut i.items {
                    // Older AST constructors used metadata-free associated types.
                    // Promote them so every member can retain an identity on print.
                    if let ImplItem::AssocType(n, t) = member {
                        *member = ImplItem::Type(associated(
                            n.clone(),
                            TypeDef::Alias(t.clone()),
                            self.node(),
                        ));
                    }
                    if let ImplItem::Fn(i) | ImplItem::Type(i) = member {
                        self.item(i, &name);
                    }
                }
            }
            ItemKind::Trait(t) => {
                for member in &mut t.items {
                    if let TraitItem::AssocType(n) = member {
                        *member =
                            TraitItem::Type(associated(n.clone(), TypeDef::Opaque, self.node()));
                    }
                    if let TraitItem::Fn(i) | TraitItem::Type(i) = member {
                        self.item(i, &name);
                    }
                }
            }
            ItemKind::Resource(r) => {
                for member in &mut r.signatures {
                    self.item(member, &name);
                }
            }
            _ => {}
        }
    }
}
fn associated(name: Ident, def: TypeDef, id: NodeId) -> Item {
    Item {
        id,
        span: name.span,
        docs: vec![],
        attrs: vec![],
        is_pub: false,
        kind: ItemKind::Type(TypeDecl {
            name,
            form: None,
            generics: vec![],
            def,
        }),
    }
}
fn item_key(item: &Item) -> (&'static str, String) {
    match &item.kind {
        ItemKind::Fn(f) => ("fn", f.name.name.clone()),
        ItemKind::Type(t) => ("type", t.name.name.clone()),
        ItemKind::Enum(e) => ("enum", e.name.name.clone()),
        ItemKind::Trait(t) => ("trait", t.name.name.clone()),
        ItemKind::Resource(r) => ("resource", r.name.name.clone()),
        ItemKind::Const(c) => ("const", c.name.name.clone()),
        ItemKind::Test(t) => (
            if t.is_property { "property" } else { "test" },
            t.name.clone(),
        ),
        ItemKind::Import(i) => (
            "import",
            i.module
                .iter()
                .map(|i| i.name.as_str())
                .collect::<Vec<_>>()
                .join("."),
        ),
        ItemKind::Impl(i) => (
            "impl",
            format!(
                "{}{}",
                i.trait_
                    .as_ref()
                    .map_or(String::new(), |p| format!("{} for ", path_text(p))),
                type_text(&i.for_type)
            ),
        ),
    }
}

/// Return each repeated `id` after its first occurrence, in source order.
/// The caller can emit `E_IDENTITY_DUPLICATE` using the returned attribute span.
pub fn duplicate_ids(file: &File) -> Vec<(Span, String)> {
    let mut seen = BTreeSet::new();
    let mut duplicates = Vec::new();
    for item in &file.items {
        visit_ids(item, &mut |span, value| {
            if !seen.insert(value.to_owned()) {
                duplicates.push((span, value.to_owned()));
            }
        });
    }
    duplicates
}
fn visit_ids(item: &Item, visit: &mut impl FnMut(Span, &str)) {
    for attr in &item.attrs {
        if attr.name.name != "id" {
            continue;
        }
        if let Some(AttrArg::Str(_, value)) = attr.args.first() {
            visit(attr.span, value);
        }
    }
    match &item.kind {
        ItemKind::Impl(i) => {
            for i in &i.items {
                if let ImplItem::Fn(i) | ImplItem::Type(i) = i {
                    visit_ids(i, visit);
                }
            }
        }
        ItemKind::Trait(t) => {
            for i in &t.items {
                if let TraitItem::Fn(i) | TraitItem::Type(i) = i {
                    visit_ids(i, visit);
                }
            }
        }
        ItemKind::Resource(r) => {
            for i in &r.signatures {
                visit_ids(i, visit);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_core::{FileId, diag::Diagnostics};
    fn parse(src: &str) -> File {
        let mut d = Diagnostics::new();
        let file = crate::parse_file(FileId(0), src, 0, &mut d).0;
        assert!(!d.has_errors(), "{d:?}");
        file
    }
    fn ids(file: &File) -> BTreeMap<String, String> {
        file.items
            .iter()
            .map(|i| {
                let AttrArg::Str(_, id) = &i.attr("id").unwrap().args[0] else {
                    panic!()
                };
                (item_key(i).1, id.clone())
            })
            .collect()
    }
    #[test]
    fn idempotent_and_reorder_stable() {
        let mut a = parse("fn a() {}\nfn b() {}\n#[id(\"original\")] fn c() {}\n");
        let mut b = parse("fn b() {}\n#[id(\"original\")] fn c() {}\nfn a() {}\n");
        assert_eq!(assign_ids(&mut a, "module"), 2);
        assert_eq!(assign_ids(&mut b, "module"), 2);
        assert_eq!(ids(&a), ids(&b));
        assert_eq!(ids(&a)["a"], sha256_hex(b"module\0fn\0a\x000")[..12]);
        assert_eq!(ids(&a)["c"], "original");
        let before = a.clone();
        assert_eq!(assign_ids(&mut a, "different seed"), 0);
        assert_eq!(a, before);
        let mut ids = BTreeSet::new();
        nodes::file(&mut a, &mut |id| assert!(ids.insert(*id)));
    }
    #[test]
    fn members_and_duplicates_survive_printing() {
        let mut f = parse(
            "trait A { type Item\nfn f(self) }\nimpl A for B { type Item = i53\nfn f(self) {} }\nresource R { fn close(own self) }\n",
        );
        assert_eq!(assign_ids(&mut f, "m"), 8);
        assert!(duplicate_ids(&f).is_empty());
        let text = crate::print_file(&f);
        let mut parsed = parse(&text);
        assert_eq!(assign_ids(&mut parsed, "m"), 0);
        assert_eq!(crate::print_file(&parsed), text);
        let d = parse(
            "#[id(\"same\")] fn a() {}\nimpl A { #[id(\"same\")] type Item }\n#[id(\"same\")] fn c() {}\n",
        );
        assert_eq!(duplicate_ids(&d).len(), 2);
        assert!(duplicate_ids(&d)[0].0.start < duplicate_ids(&d)[1].0.start);
    }
}
