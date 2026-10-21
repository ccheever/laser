use crate::{
    backend,
    commands::Compilation,
    output::{Output, record},
};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;

pub(crate) fn execute(paths: &[String], check: bool, out: &mut Output<'_>) -> Result<i32, String> {
    let mut c = Compilation::load(paths, false)?;
    c.diagnostics(out);
    let mut failed = c.errors() != 0;
    let mut write_errors = Vec::new();
    for file in &mut c.files {
        if c.parse_diags
            .items
            .iter()
            .any(|d| d.is_error() && d.span.file == file.file)
        {
            continue;
        }
        let source = c.inputs.sources.get(file.file);
        let mut count = 0;
        assign_ids(&mut file.items, &source.path, &mut count);
        let printed = match backend::call("canonical printer", || laser_syntax::print_file(file)) {
            Ok(text) => text,
            Err(message) => {
                let d = laser_core::Diagnostic::error("E_UNSUPPORTED", file.span, message);
                out.diagnostic(&d, &c.inputs.sources, &c.inputs.revision);
                failed = true;
                continue;
            }
        };
        let changed = printed != source.text;
        if changed && !check {
            if let Err(error) = std::fs::write(&source.path, printed) {
                write_errors.push(format!("{}: {error}", source.path));
                continue;
            }
        }
        failed |= check && changed;
        let mut r = record("fmt", &c.inputs.revision);
        r.set("file", source.path.as_str());
        r.set("changed", changed);
        r.set("ids_assigned", count);
        out.emit(r);
    }
    if write_errors.is_empty() {
        Ok(i32::from(failed))
    } else {
        Err(write_errors.join("\n"))
    }
}

// @ref LLP 0001.002#32-stable-identities-and-layout — assign once and preserve thereafter
fn assign_ids(items: &mut [Item], namespace: &str, count: &mut i64) {
    for (ordinal, item) in items.iter_mut().enumerate() {
        let name = item
            .name()
            .map(|n| n.name.clone())
            .unwrap_or_else(|| match &item.kind {
                ItemKind::Test(t) => t.name.clone(),
                _ => format!("item{ordinal}"),
            });
        let key = format!("{namespace}/{name}/{ordinal}");
        if item.attr("id").is_none() {
            let hash = laser_core::revision_of(&[key.as_bytes()]);
            let span = Span::new(item.span.file, item.span.start, item.span.start);
            item.attrs.push(Attr {
                id: NodeId::DUMMY,
                span,
                name: Ident {
                    id: NodeId::DUMMY,
                    span,
                    name: "id".into(),
                },
                args: vec![AttrArg::Str(span, format!("i_{}", &hash[7..31]))],
            });
            *count += 1;
        }
        match &mut item.kind {
            ItemKind::Impl(i) => {
                for member in &mut i.items {
                    if let ImplItem::Fn(f) = member {
                        assign_ids(std::slice::from_mut(f), &key, count);
                    }
                }
            }
            ItemKind::Trait(t) => {
                for member in &mut t.items {
                    if let TraitItem::Fn(f) = member {
                        assign_ids(std::slice::from_mut(f), &key, count);
                    }
                }
            }
            ItemKind::Resource(r) => assign_ids(&mut r.signatures, &key, count),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identities_survive_reformatting_and_later_item_additions() {
        let span = Span::new(laser_core::FileId(0), 0, 0);
        let item = |name: &str| Item {
            id: NodeId(0),
            span,
            docs: vec![],
            attrs: vec![],
            is_pub: false,
            kind: ItemKind::Type(TypeDecl {
                name: Ident {
                    id: NodeId(1),
                    span,
                    name: name.into(),
                },
                form: Some(Form::Value),
                generics: vec![],
                def: TypeDef::Record(vec![]),
            }),
        };
        let mut items = vec![item("One")];
        let mut count = 0;
        assign_ids(&mut items, "a.lsr", &mut count);
        assert_eq!(count, 1);
        let original = items[0].attrs.clone();
        items.insert(0, item("Earlier"));
        count = 0;
        assign_ids(&mut items, "a.lsr", &mut count);
        assert_eq!(count, 1);
        assert_eq!(items[1].attrs, original);
        count = 0;
        assign_ids(&mut items, "a.lsr", &mut count);
        assert_eq!(count, 0);
    }
}
