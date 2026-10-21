use crate::{commands::Compilation, input::Inputs, query::type_name};
use laser_core::{Json, SourceMap, diag::Diagnostics};
use laser_pilot::eval::program::Program;
use laser_sema::Ty;
use laser_syntax::ast::{Block, ItemKind, StmtKind};
use std::{collections::BTreeMap, path::Path, sync::Arc};

pub(crate) struct Expression {
    pub program: Arc<Program>,
    pub block: Block,
    pub bindings: Vec<String>,
    pub ty: Option<String>,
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
        // Session files may exist only in memory, so the supplied spelling is
        // also the canonical identity.
        paths.push(std::path::PathBuf::from(&path));
        sources.add(path, text);
    }
    Inputs {
        sources,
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
    roots: &BTreeMap<String, String>,
    next_node: u32,
) -> Result<Expression, Vec<Json>> {
    let sources = c.inputs.sources.files();
    let source = match module {
        None => sources.first(),
        Some(module) => sources.iter().find(|s| {
            s.path == module
                || Path::new(&s.path).file_stem().and_then(|s| s.to_str()) == Some(module)
                || Path::new(&s.path)
                    .parent()
                    .is_some_and(|p| p.to_string_lossy().replace('/', ".") == module)
        }),
    };
    let Some(source) = source else {
        let mut j = Json::object();
        j.set("kind", "error");
        j.set("code", "E_UNRESOLVED_NAME");
        j.set("message", "unknown evaluation module");
        return Err(vec![j]);
    };
    let roots = roots
        .iter()
        .filter(|(name, _)| {
            expr.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|part| part == name.as_str())
        })
        .collect::<BTreeMap<_, _>>();
    let mut bindings = vec!["caps".to_string()];
    let mut text = String::from("test \"__session_eval\" {\nlet caps = Caps.fake()\n");
    for (i, (name, _)) in roots.iter().enumerate() {
        text.push_str(&format!("let {name} = __session_root_{i}()\n"));
        bindings.push(name.to_string());
    }
    text.push_str(expr);
    text.push_str("\n}\n");
    for (i, (_, ty)) in roots.iter().enumerate() {
        text.push_str(&format!("fn __session_root_{i}() -> ({ty}) ! {{}} todo\n"));
    }
    let mut sm = c.inputs.sources.clone();
    let synthetic_path = Path::new(&source.path)
        .with_file_name("__session_eval.lsr")
        .to_string_lossy()
        .into_owned();
    let file_id = sm.add(synthetic_path, text.clone());
    let next = crate::nodes::locations(&c.files)
        .iter()
        .map(|(id, _)| id.0)
        .max()
        .unwrap_or(0)
        .saturating_add(100_000)
        .max(next_node);
    let mut diags = Diagnostics::new();
    let (mut file, next_node) = laser_syntax::parse_file(file_id, &text, next, &mut diags);
    if file.items.len() != roots.len() + 1
        || !matches!(file.items.first().map(|i| &i.kind), Some(ItemKind::Test(_)))
    {
        diags.error(
            "E_UNEXPECTED_TOKEN",
            file.span,
            "eval accepts an expression or statements, not top-level declarations",
        );
    }
    let mut files = c.files.clone();
    // Keep the synthetic file last so existing item identities do not depend on the expression.
    file.profile = c
        .files
        .iter()
        .find(|f| f.file == source.id)
        .and_then(|f| f.profile.clone());
    files.push(file);
    let paths = crate::commands::source_paths(&sm);
    let tables = laser_sema::check_package_with_paths(&files, &paths, &mut diags);
    if diags.has_errors() {
        return Err(diags
            .items
            .iter()
            .map(|d| d.to_json(&sm, &c.inputs.revision))
            .collect());
    }
    let ItemKind::Test(test) = &files.last().unwrap().items[0].kind else {
        unreachable!()
    };
    let mut block = test.body.clone();
    block.stmts.drain(..bindings.len());
    let ty = block
        .stmts
        .last()
        .and_then(|s| match &s.kind {
            StmtKind::Expr(e) => tables.types.get(&e.id),
            _ => None,
        })
        .filter(|t| !matches!(t, Ty::Error | Ty::Infer(_)))
        .map(|t| type_name(t, &tables));
    Ok(Expression {
        program: laser_pilot::session::checked_program(&files, &tables),
        block,
        bindings,
        ty,
        next_node,
    })
}
