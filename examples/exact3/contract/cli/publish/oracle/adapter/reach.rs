use crate::{CompileError, Manifest, native};
use contract_syntax::{File, Node};
use exact_plan::Plan;
use serde_json::Value;
use std::path::Path;

fn canonical(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut tape = vec![0; bytes.len().max(2)];
    let mut dst = vec![0; bytes.len() + 128];
    loop {
        match cli_k::cli_publish_json(bytes, &mut tape, &mut dst).unwrap() {
            -1 => dst.resize(dst.len() * 2, 0),
            -2 => {
                let mut msg = [0; 256];
                let n = cli_k::cli_publish_parse_error(bytes, tape[0], tape[1], &mut msg).unwrap();
                return Err(String::from_utf8(msg[..n as usize].to_vec()).unwrap());
            }
            n => {
                dst.truncate(n as usize);
                return Ok(dst);
            }
        }
    }
}
fn catalog(root: &Path, file: &str) -> Result<Vec<u8>, String> {
    let error = |code, doc: &[u8]| {
        let mut msg = vec![0; file.len() + doc.len() + 256];
        let n = cli_k::cli_reach_catalog_error(code, file.as_bytes(), doc, &mut msg).unwrap();
        String::from_utf8(msg[..n as usize].to_vec()).unwrap()
    };
    let text = std::fs::read_to_string(root.join(file))
        .map_err(|e| error(-3, e.to_string().as_bytes()))?;
    let doc = canonical(text.as_bytes()).map_err(|e| error(-3, e.as_bytes()))?;
    let mut ids = vec![0; doc.len() / 32 + 1];
    match cli_k::cli_reach_catalog(&doc, &mut ids).unwrap() {
        0 => Ok(doc),
        code => Err(error(code, &doc)),
    }
}
// Rust owns the caller's Plan. K admits its current image, interns text,
// changes one row and saves the resulting image before the next callback.
pub(crate) fn edit_plan(
    plan: &mut Plan,
    action: u32,
    arg: usize,
    text: &[u8],
) -> Result<(), String> {
    let data = plan.encode();
    let mode = if !plan.snapshot_entry.is_empty() {
        2
    } else {
        u32::from(plan.surface == "terminal")
    };
    let invalid = || "invalid manifest Plan edit".to_owned();
    let limit = data
        .len()
        .checked_add(text.len())
        .and_then(|n| n.checked_add(256))
        .filter(|&n| n <= u32::MAX as usize)
        .ok_or_else(invalid)?;
    let mut dst = Vec::new();
    dst.try_reserve_exact(limit).map_err(|_| invalid())?;
    dst.resize(limit, 0);
    // The scratch projection holds five words per resource and derive,
    // two per argument, one per slot and one per resource page.
    let mut scratch = Vec::new();
    scratch
        .try_reserve_exact(data.len())
        .map_err(|_| invalid())?;
    scratch.resize(data.len(), 0);
    let n = cli_k::cli_reach_edit(
        &data,
        mode,
        plan.snapshot_entry.as_bytes(),
        action,
        u32::try_from(arg).map_err(|_| invalid())?,
        text,
        &mut scratch,
        &mut dst,
    )
    .map_err(|_| invalid())?;
    let bytes = dst
        .get(..usize::try_from(n).map_err(|_| invalid())?)
        .ok_or_else(invalid)?;
    *plan = match mode {
        2 => Plan::decode_snapshot(bytes, &plan.snapshot_entry),
        1 => Plan::decode_terminal(bytes),
        _ => Plan::decode(bytes),
    }
    .map_err(|_| invalid())?;
    Ok(())
}

fn substitute(plan: &mut Plan, i: usize, kind: u32, value: &[u8]) -> Result<(), String> {
    let doc = canonical(plan.str(plan.modules[i].substitute).as_bytes()).unwrap_or_default();
    let size = doc.len() + value.len() + 32;
    let mut tmp = vec![0; size];
    let mut tape = vec![0; size];
    let mut dst = vec![0; size];
    let n = cli_k::cli_reach_substitute(kind, &doc, value, &mut tmp, &mut tape, &mut dst).unwrap();
    if n != 0 {
        edit_plan(
            plan,
            2,
            i,
            dst.get(..usize::try_from(n).map_err(|_| "invalid substitution")?)
                .ok_or("invalid substitution")?,
        )?;
    }
    Ok(())
}
fn token(doc: &[u8], pos: u32) -> String {
    let mut bytes = vec![0; doc.len()];
    let n = cli_k::base_unquote(doc, pos, &mut [0], &mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
fn faces(intents: &Value, plan: &mut Plan) -> Result<(), (i64, String)> {
    let Some(tools) = intents.get("tools").and_then(Value::as_object) else {
        return Ok(());
    };
    let kinds = intents["entities"].to_string();
    let mut names = Vec::new();
    let mut ends = Vec::new();
    for tool in &plan.tools {
        names.extend_from_slice(plan.str(tool.name).as_bytes());
        ends.push(u32::try_from(names.len()).expect("Plan string table extent"));
    }
    for (name, face) in tools {
        let index = cli_k::cli_reach_tool(&names, &ends, name.as_bytes())
            .unwrap()
            .checked_sub(1)
            .map(|i| i as usize);
        let sig = index
            .map(|i| crate::faces::tool_signature(plan, i).to_string())
            .unwrap_or_default();
        let desc = index
            .map(|i| plan.str(plan.tools[i].description))
            .unwrap_or("");
        let json = face.to_string();
        let mut dst = vec![0; json.len() + 32];
        let mut info = [0; 2];
        let n = cli_k::cli_reach_face(
            name.as_bytes(),
            desc.as_bytes(),
            sig.as_bytes(),
            json.as_bytes(),
            kinds.as_bytes(),
            &mut info,
            &mut dst,
        )
        .unwrap();
        if n < 0 {
            let mut msg = vec![0; 512 + 2 * name.len() + sig.len() + json.len()];
            let count = cli_k::cli_reach_error(
                n,
                name.as_bytes(),
                sig.as_bytes(),
                json.as_bytes(),
                &info,
                &mut msg,
            )
            .unwrap();
            let text = std::str::from_utf8(&msg[..count as usize]).unwrap();
            return Err((n, text.into()));
        }
        let mut tags = vec![0; n as usize];
        let count = cli_k::cli_reach_doors(&dst[..n as usize], &mut tags).unwrap();
        let mut updated = face.clone();
        updated["doors"] = Value::Array(
            tags[..count as usize]
                .iter()
                .map(|&d| Value::String(["apple", "android", "web"][d as usize - 1].into()))
                .collect(),
        );
        let i = index.unwrap();
        updated["digest"] = Value::String(crate::faces::face_digest(plan, i, &updated));
        edit_plan(plan, 3, i, updated.to_string().as_bytes()).map_err(|m| (0, m))?;
    }
    Ok(())
}

// Borrow one compiler dictionary set for the entire auth callback. No
// source text or OS path is encoded into a K pointer.
pub(crate) struct SourceLease<'a> {
    src: &'a crate::sources::Sources,
    columns: Vec<u32>,
}
impl<'a> SourceLease<'a> {
    pub(crate) fn new(src: &'a crate::sources::Sources) -> Self {
        let mut columns = Vec::new();
        for (i, _) in src.paths().iter().enumerate() {
            let id = u32::try_from(i).unwrap();
            columns.extend([
                id,
                id,
                if src.home(i).is_some() { id } else { u32::MAX },
                id,
                id,
            ]);
        }
        Self { src, columns }
    }
    pub(crate) fn unit(&self, id: u32) -> (&Path, &crate::resolve::Origin) {
        let mut ids = [u32::MAX; 2];
        assert_eq!(
            cli_k::cli_reach_source(&self.columns, id, &mut ids).unwrap(),
            1
        );
        assert!((ids[0] as usize) < self.src.paths().len());
        (
            &self.src.paths()[ids[0] as usize],
            &self.src.origins[ids[1] as usize],
        )
    }
    pub(crate) fn path(&self, span: contract_syntax::Span) -> &Path {
        self.unit(span.source_id).0
    }
    pub(crate) fn resolve(&self, mut e: CompileError) -> CompileError {
        let mut paths: Vec<_> = self.src.paths().iter().map(|p| p.as_path()).collect();
        let mut locations = Vec::new();
        for (span, file) in std::iter::once((e.span, e.file.as_deref()))
            .chain(e.related.iter().map(|r| (r.span, r.file.as_deref())))
        {
            let slot = file.map_or(u32::MAX, |p| {
                paths.push(p);
                u32::try_from(paths.len() - 1).unwrap()
            });
            locations.extend([span.line, span.col, span.end_col, span.source_id, slot]);
        }
        let mut words = vec![u32::MAX; 1 + e.related.len()];
        assert_eq!(
            cli_k::cli_reach_resolve(&self.columns, &locations, &mut words).unwrap(),
            1
        );
        assert!(words.iter().all(|&i| (i as usize) < paths.len()));
        let resolved: Vec<_> = words
            .iter()
            .map(|&i| paths[i as usize].to_path_buf())
            .collect();
        let mut files = resolved.into_iter();
        e.file = Some(files.next().unwrap().into_boxed_path());
        for (item, path) in e.related.iter_mut().zip(files) {
            item.file = Some(path);
        }
        e
    }
}
fn refusal(
    path: &Path,
    op: u32,
    code: i64,
    current: &str,
    wanted: &str,
    cause: &str,
) -> Vec<CompileError> {
    let mut words = [u32::MAX; 6];
    let mut text = vec![0; current.len() + wanted.len() + cause.len() + 256];
    let n = cli_k::cli_reach_failure(
        op,
        code,
        current.as_bytes(),
        wanted.as_bytes(),
        cause.as_bytes(),
        &mut words,
        &mut text,
    )
    .unwrap();
    assert!(n >= 0 && n as usize <= text.len());
    text.truncate(n as usize);
    vec![crate::publication::diagnostic::error(
        words,
        String::from_utf8(text).unwrap(),
        &[path],
    )]
}

pub(crate) fn from_manifest(
    path: &Path,
    root: &Path,
    file: &File,
    plan: &mut Plan,
    manifest: &Manifest,
    sources: &crate::sources::Sources,
) -> Result<(), Vec<CompileError>> {
    let mut state = [0; 4];
    let mut nav = false;
    let mut extensions = Vec::new();
    let mut items = Vec::new();
    let json = manifest.json.to_string();
    let doc = json.as_bytes();
    loop {
        let op = cli_k::cli_reach_next(
            &mut state,
            manifest.declared,
            plan.app_id.as_bytes(),
            manifest.id.as_bytes(),
            doc,
            nav,
            &extensions,
        )
        .unwrap();
        match op {
            0 => return Ok(()),
            1 | 2 => crate::manifest::auth::check_build(
                path,
                root,
                file,
                plan,
                (op == 1).then_some(manifest),
                &SourceLease::new(sources),
            )?,
            3 => {
                for (word, platforms) in
                    native::hatch_rows(manifest).map_err(|m| refusal(path, op, 0, "", "", &m))?
                {
                    edit_plan(plan, 1, platforms as usize, word.as_bytes())
                        .map_err(|m| refusal(path, 3, 0, "", "", &m))?
                }
            }
            4 => {
                nav = file.components.first().is_some_and(|root| {
                    root.view.iter().any(|node| match node {
                        Node::Element { attrs, .. } => attrs
                            .iter()
                            .any(|a| cli_k::cli_reach_navigation(0, 1, a.name.as_bytes()).unwrap()),
                        _ => false,
                    })
                });
                extensions = plan
                    .modules
                    .iter()
                    .map(|m| cli_k::cli_reach_extension(plan.str(m.extension).as_bytes()).unwrap())
                    .collect();
            }
            5 => substitute(
                plan,
                state[1] as usize - 1,
                1,
                &doc[state[2] as usize..state[3] as usize],
            )
            .map_err(|m| refusal(path, 3, 0, "", "", &m))?,
            6 => {
                items = catalog(root, &token(doc, state[2]))
                    .map_err(|m| refusal(path, op, 0, "", "", &m))?
            }
            7 => substitute(plan, state[1] as usize - 1, 3, &items)
                .map_err(|m| refusal(path, 3, 0, "", "", &m))?,
            8 => faces(&manifest.json["intents"], plan).map_err(|(code, m)| {
                refusal(path, if code == 0 { 3 } else { op }, code, "", "", &m)
            })?,
            9 => {
                plan.app_id.clone_from(&manifest.id);
                return Ok(());
            }
            10..=13 => return Err(refusal(path, op, 0, &plan.app_id, &manifest.id, "")),
            _ => unreachable!(),
        }
    }
}
