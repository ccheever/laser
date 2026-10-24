use crate::{commands::Compilation, input::Inputs, session_types::RootTypes};
use laser_core::{Json, SourceMap, diag::Diagnostics};
use laser_pilot::eval::program::Program;
use laser_sema::{DefId, Tables, Ty};
use laser_syntax::ast::ParamMode;
use laser_syntax::ast::*;
use std::{collections::BTreeMap, path::Path, sync::Arc};

pub(crate) struct Expression {
    pub program: Arc<Program>,
    pub block: Block,
    pub bindings: Vec<String>,
    pub ty: Option<Ty>,
    pub next_node: u32,
}
pub(crate) fn inputs(files: BTreeMap<String, String>) -> Inputs {
    let revision = laser_core::revision_of(
        &files
            .iter()
            .flat_map(|(p, t)| [p.as_bytes(), t.as_bytes()])
            .collect::<Vec<_>>(),
    );
    let mut sources = SourceMap::new();
    let mut paths = Vec::new();
    for (path, text) in files {
        // Virtual sources have no filesystem identity; their module paths use
        // normalized components while diagnostics retain the supplied spelling.
        paths.push(crate::input::normalize(Path::new(&path)));
        sources.add(path, text);
    }
    Inputs {
        sources,
        in_memory: true,
        canonical_paths: paths.clone(),
        paths,
        revision,
    }
}
pub(crate) fn diagnostics(c: &Compilation) -> Vec<Json> {
    c.parse_diags
        .items
        .iter()
        .chain(&c.check_diags.items)
        .map(|d| d.to_json(&c.inputs.sources, &c.inputs.revision))
        .collect()
}

// A synthetic test supplies the same async/fake context as an isolated Pilot test.
// Root accessor holes exist only for checking; the runtime binds the real World cells.
pub(crate) fn expression(
    c: &Compilation,
    expr: &str,
    module: Option<&str>,
    roots: &BTreeMap<String, Ty>,
    next_node: u32,
) -> Result<Expression, Vec<Json>> {
    let checked = c.tables.as_ref().unwrap();
    let module = module.unwrap_or("");
    let Some(&module_id) = checked.module_paths.get(module) else {
        return Err(vec![error(
            "E_UNRESOLVED_NAME",
            "unknown evaluation module",
        )]);
    };
    let candidates = c
        .module_paths
        .iter()
        .flat_map(|(_, p)| Path::new(p).parent().unwrap_or(Path::new("")).ancestors())
        .filter(|dir| dir.to_string_lossy().replace('/', ".") == module)
        .collect::<std::collections::BTreeSet<_>>();
    let directory = match candidates.len() {
        1 => *candidates.first().unwrap(),
        _ => {
            return Err(vec![error(
                "E_UNRESOLVED_NAME",
                "ambiguous evaluation module",
            )]);
        }
    };
    let source_id = c
        .module_paths
        .iter()
        .find(|(_, p)| Path::new(p).parent() == Some(directory))
        .map(|(id, _)| *id);
    let mut parse_diags = Diagnostics::new();
    let preliminary = format!("test \"__session_eval\" {{\n{expr}\n}}\n");
    let preliminary = laser_syntax::parse_file(
        source_id.unwrap_or(laser_core::FileId(0)),
        &preliminary,
        0,
        &mut parse_diags,
    )
    .0;
    let free = match preliminary.items.first().map(|i| &i.kind) {
        Some(ItemKind::Test(test)) => crate::session_names::free_names(&test.body),
        _ => Default::default(),
    };
    let roots = roots
        .iter()
        .filter(|(name, _)| free.contains(*name))
        .collect::<BTreeMap<_, _>>();
    let mut types = RootTypes::new(c);
    let mut bindings = vec!["caps".to_string()];
    let mut text = String::from("test \"__session_eval\" {\nlet caps = Caps.fake()\n");
    for (i, (name, _)) in roots.iter().enumerate() {
        text.push_str(&format!("let {name} = __session_root_{i}()\n"));
        bindings.push(name.to_string());
    }
    text.push_str(expr);
    text.push_str("\n}\n");
    for (i, (_, ty)) in roots.iter().enumerate() {
        let ty = types.render(ty, module_id);
        text.push_str(&format!("fn __session_root_{i}() -> ({ty}) ! {{}} todo\n"));
    }
    let mut sm = c.inputs.sources.clone();
    let synthetic_path = directory
        .join("__session_eval.lsr")
        .to_string_lossy()
        .into_owned();
    let file_id = sm.add(synthetic_path.clone(), text.clone());
    let next = crate::nodes::locations(&c.files)
        .iter()
        .map(|(id, _)| id.0)
        .max()
        .unwrap_or(0)
        .saturating_add(100_000)
        .max(next_node);
    let mut diags = Diagnostics::new();
    let (mut file, mut next_node) = laser_syntax::parse_file(file_id, &text, next, &mut diags);
    if file.items.len() != roots.len() + 1
        || !matches!(file.items.first().map(|i| &i.kind), Some(ItemKind::Test(_)))
    {
        diags.error(
            "E_UNEXPECTED_TOKEN",
            file.span,
            "eval accepts an expression or statements, not top-level declarations",
        );
    }
    if diags.has_errors() {
        return Err(diags
            .items
            .iter()
            .map(|d| d.to_json(&sm, &c.inputs.revision))
            .collect());
    }
    let mut files = c.files.clone();
    file.profile = c
        .files
        .iter()
        .find(|f| Some(f.file) == source_id)
        .and_then(|f| f.profile.clone());
    let ItemKind::Test(test) = &mut file.items[0].kind else {
        unreachable!()
    };
    let original_block = test.body.clone();
    let result_expr = if let Some(Stmt {
        kind: StmtKind::Expr(expr),
        ..
    }) = test.body.stmts.last_mut()
    {
        let original = expr.clone();
        let span = expr.span;
        let pat = Pattern {
            id: laser_core::NodeId(next_node),
            span,
            kind: PatternKind::Wild,
        };
        let last = test.body.stmts.last_mut().unwrap();
        last.kind = StmtKind::Let {
            ghost: false,
            mutable: false,
            pat,
            ty: None,
            init: original.clone(),
        };
        Some(original.id)
    } else {
        None
    };
    next_node += 2;
    let mut paths = c.module_paths.clone();
    types.append(&mut files, &mut sm, &mut paths, &mut next_node, &mut diags);
    files.push(file);
    paths.push((file_id, synthetic_path));
    let tables = laser_sema::check_package_with_paths(&files, &paths, &mut diags);
    for (i, (_, expected)) in roots.iter().enumerate() {
        let accessor = &files.last().unwrap().items[i + 1];
        let actual = tables.res(accessor.id).and_then(|r| match r {
            laser_sema::Res::Def(d) => tables.fn_sigs.get(&d),
            _ => None,
        });
        if actual.is_some_and(|s| canonical_type(&s.ret, &tables, checked) != **expected) {
            diags.error(
                "E_TYPE_MISMATCH",
                accessor.span,
                "retained root semantic identity changed during checking",
            );
        }
    }
    if diags.has_errors() {
        return Err(diags
            .items
            .iter()
            .map(|d| d.to_json(&sm, &c.inputs.revision))
            .collect());
    }
    let mut block = original_block;
    block.stmts.drain(..bindings.len());
    let ty = result_expr
        .and_then(|id| tables.types.get(&id))
        .cloned()
        .unwrap_or(Ty::Unit);
    let ty =
        (!matches!(ty, Ty::Error | Ty::Infer(_))).then(|| canonical_type(&ty, &tables, checked));
    Ok(Expression {
        program: laser_pilot::session::checked_program(&files, &tables),
        block,
        bindings,
        ty,
        next_node: next_node + 3 + files.last().unwrap().items.len() as u32,
    })
}

fn error(code: &str, message: &str) -> Json {
    let mut j = Json::object();
    j.set("kind", "error");
    j.set("code", code);
    j.set("message", message);
    j
}

fn canonical_type(ty: &Ty, from: &Tables, loaded: &Tables) -> Ty {
    match ty {
        Ty::Adt { def, args } => {
            let info = from.def(*def);
            let def = if info.span.is_none() {
                *def
            } else {
                loaded
                    .defs
                    .iter()
                    .position(|d| d.node == info.node && d.kind == info.kind)
                    .map(|i| DefId(i as u32))
                    .unwrap_or(*def)
            };
            Ty::Adt {
                def,
                args: args
                    .iter()
                    .map(|t| canonical_type(t, from, loaded))
                    .collect(),
            }
        }
        Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| canonical_type(t, from, loaded)).collect()),
        Ty::View { mutable, elem } => Ty::View {
            mutable: *mutable,
            elem: Box::new(canonical_type(elem, from, loaded)),
        },
        Ty::Fn {
            is_async,
            params,
            param_modes,
            ret,
            effects,
            uses,
        } => Ty::Fn {
            is_async: *is_async,
            params: params
                .iter()
                .map(|t| canonical_type(t, from, loaded))
                .collect(),
            ret: Box::new(canonical_type(ret, from, loaded)),
            effects: effects.clone(),
            // Legacy internally built function types carry no modes; a parsed
            // type carries one per parameter. Both mean Default when absent.
            param_modes: (0..params.len())
                .map(|i| param_modes.get(i).copied().unwrap_or(ParamMode::Default))
                .collect(),
            uses: uses.clone(),
        },
        _ => ty.clone(),
    }
}
