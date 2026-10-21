//! Checked bridges let a retained private nominal type cross evaluation scopes.
//! @ref LLP 0001.002#3-modules-packages-and-visibility — preserve identity without widening source visibility
use crate::{commands::Compilation, query::type_name};
use laser_core::{FileId, SourceMap, diag::Diagnostics};
use laser_sema::{DefId, Ty};
use laser_syntax::ast::*;
use std::{collections::BTreeMap, path::Path};

pub(crate) struct RootTypes<'a> {
    compilation: &'a Compilation,
    aliases: Vec<(Ty, DefId, String, String)>,
    imports: BTreeMap<(DefId, DefId), String>,
    serial: usize,
}
impl<'a> RootTypes<'a> {
    pub fn new(compilation: &'a Compilation) -> Self {
        Self {
            compilation,
            aliases: vec![],
            imports: BTreeMap::new(),
            serial: 0,
        }
    }
    pub fn render(&mut self, ty: &Ty, module: DefId) -> String {
        let tables = self.compilation.tables.as_ref().unwrap();
        match ty {
            Ty::Adt { def, args } => {
                let info = tables.def(*def);
                let owner = info.parent.unwrap();
                if info.span.is_some() && owner != module {
                    let name = if let Some((_, _, name, _)) =
                        self.aliases.iter().find(|(t, ..)| t == ty)
                    {
                        name.clone()
                    } else {
                        let name = format!("__session_type_{}", self.serial);
                        self.serial += 1;
                        let rhs = self.render(ty, owner);
                        self.aliases.push((ty.clone(), owner, name.clone(), rhs));
                        name
                    };
                    let alias = self
                        .imports
                        .entry((module, owner))
                        .or_insert_with(|| format!("__session_module_{}_{}", module.0, owner.0));
                    return format!("{alias}.{name}");
                }
                let mut name = info.name.clone();
                if !args.is_empty() {
                    name.push_str(&format!(
                        "<{}>",
                        args.iter()
                            .map(|t| self.render(t, module))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
                name
            }
            Ty::Tuple(ts) => format!(
                "({})",
                ts.iter()
                    .map(|t| self.render(t, module))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Ty::View { mutable, elem } => format!(
                "[]{}{}",
                if *mutable { "mut " } else { "" },
                self.render(elem, module)
            ),
            Ty::Fn {
                is_async,
                params,
                param_modes,
                ret,
                effects,
                uses,
            } => format!(
                "{}fn({}) -> {} ! {{{}}}{}",
                if *is_async { "async " } else { "" },
                params
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        let mode = match param_modes.get(i) {
                            Some(laser_syntax::ast::ParamMode::Inout) => "inout ",
                            Some(laser_syntax::ast::ParamMode::Own) => "own ",
                            Some(laser_syntax::ast::ParamMode::Read) => "read ",
                            _ => "",
                        };
                        format!("{mode}{}", self.render(t, module))
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
                self.render(ret, module),
                effects
                    .effects
                    .iter()
                    .map(|e| e.name())
                    .collect::<Vec<_>>()
                    .join(", "),
                // An omitted bound is unbounded; an explicit empty one is `uses {}`.
                match uses {
                    None => String::new(),
                    Some(caps) if caps.is_empty() => " uses {}".to_string(),
                    Some(caps) => format!(" uses {}", caps.join(", ")),
                }
            ),
            _ => type_name(ty, tables),
        }
    }
    pub fn append(
        self,
        files: &mut Vec<File>,
        sources: &mut SourceMap,
        paths: &mut Vec<(FileId, String)>,
        next: &mut u32,
        diags: &mut Diagnostics,
    ) {
        // Dependencies precede their aliases, including private generic arguments
        // from another module. Concrete aliases need no generic-alias support.
        for (_, module, name, rhs) in &self.aliases {
            let path = self
                .directory(*module)
                .join(format!("{name}.lsr"))
                .to_string_lossy()
                .into_owned();
            let text = format!("pub type {name} = {rhs}\n");
            let id = sources.add(path.clone(), text.clone());
            let (file, end) = laser_syntax::parse_file(id, &text, *next, diags);
            *next = end;
            files.push(file);
            paths.push((id, path));
        }
        for ((module, owner), alias) in &self.imports {
            let path = self
                .directory(*module)
                .join(format!("{alias}.lsr"))
                .to_string_lossy()
                .into_owned();
            let text = format!("import placeholder as {alias}\n");
            let id = sources.add(path.clone(), text.clone());
            let (mut file, end) = laser_syntax::parse_file(id, &text, *next, diags);
            *next = end;
            let ItemKind::Import(import) = &mut file.items[0].kind else {
                unreachable!()
            };
            let tables = self.compilation.tables.as_ref().unwrap();
            let module_path = tables
                .module_paths
                .iter()
                .find(|(_, id)| *id == owner)
                .unwrap()
                .0;
            let template = import.module[0].clone();
            import.module = module_path
                .split('.')
                .filter(|p| !p.is_empty())
                .map(|p| {
                    let id = laser_core::NodeId(*next);
                    *next += 1;
                    Ident {
                        id,
                        name: p.into(),
                        ..template.clone()
                    }
                })
                .collect();
            files.push(file);
            paths.push((id, path));
        }
    }
    fn directory(&self, module: DefId) -> &Path {
        let tables = self.compilation.tables.as_ref().unwrap();
        let path = tables
            .module_paths
            .iter()
            .find(|(_, id)| **id == module)
            .unwrap()
            .0;
        self.compilation
            .module_paths
            .iter()
            .flat_map(|(_, p)| Path::new(p).parent().unwrap_or(Path::new("")).ancestors())
            .find(|dir| dir.to_string_lossy().replace('/', ".") == *path)
            .unwrap()
    }
}
