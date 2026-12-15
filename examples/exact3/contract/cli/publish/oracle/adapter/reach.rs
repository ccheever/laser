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
fn substitute(plan: &mut Plan, i: usize, kind: u32, value: &[u8]) {
    let doc = canonical(plan.str(plan.modules[i].substitute).as_bytes()).unwrap_or_default();
    let size = doc.len() + value.len() + 32;
    let mut tmp = vec![0; size];
    let mut tape = vec![0; size];
    let mut dst = vec![0; size];
    let n = cli_k::cli_reach_substitute(kind, &doc, value, &mut tmp, &mut tape, &mut dst).unwrap();
    if n != 0 {
        plan.set_module_substitute(i, std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}
fn token(doc: &[u8], pos: u32) -> String {
    let mut bytes = vec![0; doc.len()];
    let n = cli_k::base_unquote(doc, pos, &mut [0], &mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
fn faces(intents: &Value, plan: &mut Plan) -> Result<(), (String, String)> {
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
            let (id, detail) = text.split_once(": ").unwrap();
            return Err((id.into(), detail.into()));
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
            0=>return Ok(()),
            1|2=>crate::manifest::auth::check_build(path,root,file,plan,(op==1).then_some(manifest),sources)?,
            3=>for (word,platforms) in native::hatch_rows(manifest).map_err(|m|refuse("app-manifest",m))?{
                plan.add_hatch(&word,platforms)
            },
            4=>{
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
            5=>substitute(plan,state[1] as usize-1,1,&doc[state[2] as usize..state[3] as usize]),
            6=>items=catalog(root,&token(doc,state[2])).map_err(|m|refuse("purchases-catalog",m))?,
            7=>substitute(plan,state[1] as usize-1,3,&items),
            8=>faces(&manifest.json["intents"],plan).map_err(|(id,m)|refuse(&id,m))?,
            9=>{plan.app_id.clone_from(&manifest.id);return Ok(())}
            10=>return Err(refuse("app-identity",format!("the plan names app {}, but app.json names {}",plan.app_id,manifest.id))),
            11=>return Err(refuse("quick-actions-root","a quick action opens its url at the navigation root, and the root component's outermost node has no `navigate=` (LLP 1133.023 D1; docs/recipes/navigation-stack.md)".into())),
            12=>return Err(refuse("search-index-root","a search result opens its entry's url at the navigation root, and the root component's outermost node has no `navigate=` (LLP 1133.023 D1; docs/recipes/navigation-stack.md)".into())),
            13=>return Err(refuse("purchases-catalog","`purchases.catalog` names a JSON file beside app.json".into())),
            _=>unreachable!()
        }
    }
}
