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
fn catalog(root: &Path, at: &Value) -> Result<Vec<u8>, String> {
    let file = at
        .as_str()
        .ok_or("`purchases.catalog` names a JSON file beside app.json")?;
    let prefix = format!("`purchases.catalog`: {file}");
    let text = std::fs::read_to_string(root.join(file)).map_err(|e| format!("{prefix}: {e}"))?;
    let doc = canonical(text.as_bytes()).map_err(|e| format!("{prefix}: {e}"))?;
    let mut ids = vec![0; doc.len() / 32 + 1];
    match cli_k::cli_reach_catalog(&doc, &mut ids).unwrap() {
        0 => Ok(doc),
        -2 => Err(format!("{prefix} is a list of ItemDetails")),
        pos => {
            let item = serde_json::Deserializer::from_slice(&doc[pos as usize..])
                .into_iter::<Value>()
                .next()
                .unwrap()
                .unwrap();
            Err(format!(
                "{prefix}: each item has a unique `itemId`, a `title`, a `type` (product or subscription) and a `price` {{currency, value}}; `{item}` does not"
            ))
        }
    }
}
fn substitute(plan: &mut Plan, extensions: &[u32], kind: u32, value: &[u8]) {
    for (i, &ext) in extensions.iter().enumerate() {
        if ext != kind {
            continue;
        }
        let doc = canonical(plan.str(plan.modules[i].substitute).as_bytes()).unwrap_or_default();
        let size = doc.len() + value.len() + 32;
        let mut tmp = vec![0; size];
        let mut tape = vec![0; size];
        let mut dst = vec![0; size];
        let n =
            cli_k::cli_reach_substitute(kind, &doc, value, &mut tmp, &mut tape, &mut dst).unwrap();
        if n != 0 {
            plan.set_module_substitute(i, std::str::from_utf8(&dst[..n as usize]).unwrap())
        }
    }
}
fn token(doc: &[u8], pos: u32) -> String {
    let mut bytes = vec![0; doc.len()];
    let n = cli_k::base_unquote(doc, pos, &mut [0], &mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
fn faces(intents: &Value, plan: &mut Plan) -> Result<(), (&'static str, String)> {
    let Some(tools) = intents.get("tools").and_then(Value::as_object) else {
        return Ok(());
    };
    let kinds = intents["entities"].to_string();
    for (name, face) in tools {
        let index = plan.tools.iter().position(|t| plan.str(t.name) == name);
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
        let word = || token(json.as_bytes(), info[0]);
        let param = || token(sig.as_bytes(), info[0]);
        match n {
            -3 => {
                return Err((
                    "intents-tool",
                    format!(
                        "intents.tools names `{name}`, and the app has no `tool {name}` line (LLP 1133.023 D8)"
                    ),
                ));
            }
            -4 => {
                return Err((
                    "intents-door",
                    format!(
                        "tool `{name}`'s face names door `{}`; the doors are apple, android and web",
                        word()
                    ),
                ));
            }
            -5 => {
                return Err((
                    "intents-destroys-door",
                    format!(
                        "tool `{name}` destroys, and the {} door has no confirmation the person answers, so its face may not name it (LLP 1133.023 D10)",
                        word()
                    ),
                ));
            }
            -6 => {
                return Err((
                    "intents-web-description",
                    format!(
                        "tool `{name}`'s face reaches the web door, and its description is blank: write what the tool does between its `tool` line's quotes, which an agent reads to choose it (WebMCP §4.2 requires a description), or leave web out of the face's `doors`"
                    ),
                ));
            }
            -7 => {
                return Err((
                    "intents-web-name",
                    format!(
                        "tool `{name}`'s face reaches the web door, and its name is {} characters: a WebMCP tool name is at most 128 (WebMCP §3, tool definition), so shorten the `tool` line's name, or leave web out of the face's `doors`",
                        info[0]
                    ),
                ));
            }
            -11..=-8 => {
                let why = [
                    "`type` may only be `integer`, on a number",
                    "its entity kind is not in intents.entities",
                    "only a string may name an entity",
                    "a face's parameter is a string, number or bool",
                ][(-n - 8) as usize];
                return Err((
                    "intents-face-type",
                    format!(
                        "tool `{name}`'s parameter `{}` ({}): {why} (LLP 1133.023 D5)",
                        param(),
                        token(sig.as_bytes(), info[1])
                    ),
                ));
            }
            -12 => {
                return Err((
                    "intents-face-type",
                    format!(
                        "tool `{name}`'s face names parameter `{}`, which its action does not take",
                        word()
                    ),
                ));
            }
            -13 => {
                return Err((
                    "intents-face-type",
                    format!(
                        "tool `{name}` returns {}; a face's tool returns a string, number or bool (LLP 1133.023 D5)",
                        param()
                    ),
                ));
            }
            _ => assert!(n >= 0),
        }
        let mut updated = face.clone();
        updated["doors"] = serde_json::from_slice(&dst[..n as usize]).unwrap();
        let i = index.unwrap();
        updated["digest"] = Value::String(crate::faces::face_digest(plan, i, &updated));
        plan.set_tool_face(i, &updated.to_string());
    }
    Ok(())
}

pub(crate) fn from_manifest(
    path: &Path,
    root: &Path,
    file: &File,
    plan: &mut Plan,
    manifest: &Manifest,
    sources: &crate::sources::Sources,
) -> Result<(), Vec<CompileError>> {
    let refuse = |id: &str, message: String| {
        vec![CompileError {
            pass: "app",
            id: id.into(),
            message,
            span: Default::default(),
            file: Some(path.into()),
            related: Box::new([]),
        }]
    };
    crate::manifest::auth::check_build(
        path,
        root,
        file,
        plan,
        manifest.declared.then_some(manifest),
        sources,
    )?;
    match cli_k::cli_from_manifest(
        manifest.declared,
        plan.app_id.as_bytes(),
        manifest.id.as_bytes(),
        true,
        false,
        false,
        false,
    )
    .unwrap()
    {
        0 => return Ok(()),
        2 => {
            return Err(refuse(
                "app-identity",
                format!(
                    "the plan names app {}, but app.json names {}",
                    plan.app_id, manifest.id
                ),
            ));
        }
        _ => {}
    }
    for (word, platforms) in native::hatch_rows(manifest).map_err(|m| refuse("app-manifest", m))? {
        plan.add_hatch(&word, platforms)
    }
    let nav = file.components.first().is_some_and(|root| {
        root.view.iter().any(|node| match node {
            Node::Element { attrs, .. } => attrs
                .iter()
                .any(|a| cli_k::cli_reach_navigation(0, 1, a.name.as_bytes()).unwrap()),
            _ => false,
        })
    });
    let extensions: Vec<_> = plan
        .modules
        .iter()
        .map(|m| cli_k::cli_reach_extension(plan.str(m.extension).as_bytes()).unwrap())
        .collect();
    let shortcuts = manifest.json["shortcuts"]
        .as_array()
        .filter(|a| !a.is_empty());
    match cli_k::cli_from_manifest(true,plan.app_id.as_bytes(),manifest.id.as_bytes(),nav,shortcuts.is_some(),extensions.contains(&1),extensions.contains(&2)).unwrap(){
        3=>return Err(refuse("quick-actions-root","a quick action opens its url at the navigation root, and the root component's outermost node has no `navigate=` (LLP 1133.023 D1; docs/recipes/navigation-stack.md)".into())),
        4=>return Err(refuse("search-index-root","a search result opens its entry's url at the navigation root, and the root component's outermost node has no `navigate=` (LLP 1133.023 D1; docs/recipes/navigation-stack.md)".into())),
        _=>{}
    }
    if let Some(items) = shortcuts {
        substitute(plan, &extensions, 1, &serde_json::to_vec(items).unwrap())
    }
    if let Some(at) = manifest.json.pointer("/purchases/catalog") {
        let items = catalog(root, at).map_err(|m| refuse("purchases-catalog", m))?;
        substitute(plan, &extensions, 3, &items);
    }
    if let Some(intents) = manifest.json.get("intents") {
        faces(intents, plan).map_err(|(id, m)| refuse(id, m))?
    }
    plan.app_id.clone_from(&manifest.id);
    Ok(())
}
