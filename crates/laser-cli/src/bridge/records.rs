//! @ref LLP 0034.002#flat-values — the wire shape never contains a module-local
//! type ID. Two kernels can use the same record name with unrelated layouts.
use super::{
    Result,
    signatures::{BYTES, NUM, Sig, ident},
};
use laser_emit_c::{ParamPassing, c_param_passing};
use laser_ir::*;
use laser_syntax::{ParamMode, Span};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const FLAG: Ty = Ty::Scalar(ScalarTy::Bool);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Wire {
    U32,
    Bool,
    Bytes,
    Record(Shape),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Shape {
    pub name: String,
    pub fields: Vec<(String, Ty)>,
}

impl Shape {
    pub fn checked(name: &str, fields: Vec<(String, Ty)>) -> Result<Self> {
        let mut seen = BTreeSet::new();
        if !name.starts_with(|c: char| c.is_ascii_uppercase())
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || matches!(
                name,
                "Self" | "Uint8Array" | "Slice" | "MutSlice" | "Arena" | "Array"
            )
            || fields.is_empty()
            || fields.len() > 32
        {
            return Err(
                format!("expected a named flat record with 1 to 32 fields, found {name}").into(),
            );
        }
        for (field, ty) in &fields {
            if !ident(field)
                || matches!(field.as_str(), "self" | "super" | "crate")
                || !seen.insert(field)
                || !matches!(*ty, NUM | FLAG)
            {
                return Err(
                    format!("{name}.{field} must be a unique named u32 or bool field").into(),
                );
            }
        }
        Ok(Self {
            name: name.to_owned(),
            fields,
        })
    }
    pub fn layout(&self) -> RecordDef {
        let (fields, size, align) = solve_record_layout(&self.fields, &[], LayoutKind::Default);
        RecordDef {
            defining_mod: None,
            ownership: OwnershipKind::Copy,
            id: RecordId(0),
            name: self.name.clone(),
            is_pub: true,
            export_abi: false,
            layout_kind: LayoutKind::Default,
            layout_request: None,
            fields,
            size,
            align,
            span: Span::new(0, 0),
        }
    }
    pub fn indirect(&self) -> bool {
        c_param_passing(Ty::Record(RecordId(0)), ParamMode::In, &[self.layout()])
            == ParamPassing::ConstPtr
    }
    fn from_k(rec: &RecordDef) -> Result<Self> {
        if rec.ownership != OwnershipKind::Copy || rec.layout_kind == LayoutKind::SlabIbslV1 {
            return Err(format!("{} must be a plain copyable record", rec.name).into());
        }
        let shape = Self::checked(
            &rec.name,
            rec.fields.iter().map(|f| (f.name.clone(), f.ty)).collect(),
        )?;
        let expected = shape.layout();
        if (rec.size, rec.align) != (expected.size, expected.align)
            || rec
                .fields
                .iter()
                .zip(&expected.fields)
                .any(|(f, g)| f.offset != g.offset)
        {
            return Err(format!("unexpected native layout for {}", rec.name).into());
        }
        Ok(shape)
    }
}

impl Wire {
    pub fn from_k(m: &IrModule, ty: Ty) -> Result<Self> {
        Ok(match ty {
            NUM => Self::U32,
            FLAG => Self::Bool,
            BYTES => Self::Bytes,
            Ty::Record(r) => Self::Record(Shape::from_k(&m.records[r.0 as usize])?),
            _ => return Err(format!("unsupported bridge type {ty:?}").into()),
        })
    }
    pub fn typescript(&self) -> &str {
        match self {
            Self::U32 => "number",
            Self::Bool => "boolean",
            Self::Bytes => "Uint8Array",
            Self::Record(s) => &s.name,
        }
    }

    // The IR allocates a new slot in the importing module. Reuse the exact
    // shape for every occurrence in the script interface.
    pub fn import(&self, iface: &mut ModuleInterface) -> Result<Ty> {
        Ok(match self {
            Self::U32 => NUM,
            Self::Bool => FLAG,
            Self::Bytes => BYTES,
            Self::Record(s) => {
                if let Some(old) = iface.records.get(&s.name) {
                    if old.fields != s.fields {
                        return Err(format!("conflicting record {}", s.name).into());
                    }
                } else {
                    let layout = s.layout();
                    iface.record_names.push(s.name.clone());
                    iface.records.insert(
                        s.name.clone(),
                        ExportedRecord {
                            defining_mod: iface.name.clone(),
                            offsets: layout.fields.iter().map(|f| f.offset).collect(),
                            name: s.name.clone(),
                            layout_kind: layout.layout_kind,
                            layout_request: None,
                            export_abi: false,
                            fields: s.fields.clone(),
                            size: layout.size,
                            align: layout.align,
                        },
                    );
                }
                let index = iface
                    .record_names
                    .iter()
                    .position(|n| n == &s.name)
                    .unwrap();
                Ty::Record(RecordId(index as u32))
            }
        })
    }
}

pub(super) fn shapes(api: &[Sig]) -> impl Iterator<Item = &Shape> {
    api.iter()
        .flat_map(|s| s.params.iter().map(|(_, t)| t).chain([&s.ret]))
        .filter_map(|t| {
            if let Wire::Record(s) = t {
                Some(s)
            } else {
                None
            }
        })
}

pub(super) type ModuleTypes = BTreeMap<(String, String), Shape>;

#[derive(Default)]
pub(super) struct ScriptTypes(BTreeMap<String, Option<Shape>>);

impl ScriptTypes {
    // The same type-only import should work when its implementation moves
    // to or from a sibling .ts file. Read only direct named declarations.
    pub fn siblings(dir: &std::path::Path, entry: &str, modules: &mut ModuleTypes) -> Result<()> {
        for item in std::fs::read_dir(dir)? {
            let p = item?.path();
            let Some(stem) = p
                .file_name()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_suffix(".d.ts"))
            else {
                continue;
            };
            if stem == entry || !super::graph::module_name(stem) {
                continue;
            }
            let dts = std::fs::read_to_string(&p)?;
            let (parsed, _) = Self::parse(&dts, &ModuleTypes::new())?;
            for (name, s) in parsed.0 {
                if let Some(shape) = s {
                    let key = (stem.to_owned(), name);
                    if let Some(existing) = modules.get(&key) {
                        if existing != &shape {
                            return Err(format!(
                                "generated record does not match {stem}.{}",
                                shape.name
                            )
                            .into());
                        }
                    } else {
                        modules.insert(key, shape);
                    }
                }
            }
        }
        Ok(())
    }

    // Read the normalized declarations emitted by strict tsc. Only accept
    // complete, top-level data shapes. No inheritance or declaration merging.
    pub fn parse<'a>(dts: &'a str, modules: &ModuleTypes) -> Result<(Self, Vec<&'a str>)> {
        let mut types = Self::default();
        let mut rest = vec![];
        let mut lines = dts.lines().filter(|s| !s.is_empty()).peekable();
        while let Some(line) = lines.next() {
            if line == "export {};" {
                continue;
            }
            if let Some((list, source)) = line
                .strip_prefix("import ")
                .and_then(|l| l.split_once(" from "))
            {
                let list = list.strip_prefix("type ").unwrap_or(list);
                if list
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '$')
                    .any(|word| word == "Uint8Array")
                {
                    types.insert("Uint8Array", None);
                }
                if let Some(body) = list.strip_prefix("{ ").and_then(|s| s.strip_suffix(" }")) {
                    let module = source
                        .trim_end_matches(';')
                        .trim_matches(['\'', '"'])
                        .strip_prefix("./")
                        .unwrap_or("");
                    let module = module.strip_suffix(".lsrk").unwrap_or(module);
                    for item in body.split(", ") {
                        let name = item.strip_prefix("type ").unwrap_or(item);
                        if let Some(s) = modules.get(&(module.to_owned(), name.to_owned())) {
                            types.insert(name, Some(s.clone()));
                        }
                    }
                }
                continue;
            }
            let decl = line.strip_prefix("export ").unwrap_or(line);
            let decl = decl.strip_prefix("declare ").unwrap_or(decl);
            let interface = decl.strip_prefix("interface ");
            let other = decl
                .strip_prefix("class ")
                .or_else(|| decl.strip_prefix("enum "));
            let Some(def) = interface.or_else(|| decl.strip_prefix("type ")).or(other) else {
                rest.push(line);
                continue;
            };
            let name = def
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '$')
                .next()
                .unwrap_or("");
            let (open, end) = if interface.is_some() {
                (" {", "}")
            } else {
                (" = {", "};")
            };
            if other.is_some() || def.strip_prefix(name) != Some(open) {
                // Reserve the real name even when this declaration is
                // unsupported. A second declaration can extend the first.
                types.insert(name, None);
                rest.push(line);
                continue;
            }
            let mut fields = vec![];
            let mut valid = true;
            // Only indented lines belong to this declaration. An array
            // suffix such as }[]; must not swallow the next top-level export.
            while let Some(member) = lines.next_if(|l| l.starts_with(char::is_whitespace)) {
                let text = member.trim_start();
                let text = text.strip_prefix("readonly ").unwrap_or(text);
                match text.strip_suffix(';').and_then(|t| t.split_once(": ")) {
                    Some((field, "number")) => fields.push((field.to_owned(), NUM)),
                    Some((field, "boolean")) => fields.push((field.to_owned(), FLAG)),
                    _ => valid = false,
                }
            }
            valid &= lines.next_if(|l| *l == end).is_some();
            types.insert(
                name,
                if valid {
                    Shape::checked(name, fields).ok()
                } else {
                    None
                },
            );
        }
        Ok((types, rest))
    }
    fn insert(&mut self, name: &str, shape: Option<Shape>) {
        self.0
            .entry(name.to_owned())
            .and_modify(|slot| *slot = None)
            .or_insert(shape);
    }
    pub fn wire(&self, name: &str) -> Result<Wire> {
        Ok(match name {
            "number" => Wire::U32,
            "boolean" => Wire::Bool,
            "Uint8Array" if !self.0.contains_key(name) => Wire::Bytes,
            _ => Wire::Record(self.0.get(name).and_then(|s| s.clone()).ok_or_else(|| {
                format!("expected number, boolean, Uint8Array or a named flat record, found {name}")
            })?),
        })
    }
}
