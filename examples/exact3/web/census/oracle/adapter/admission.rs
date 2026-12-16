use crate::web_k as k;

fn census_text(bytes: &[u8], n: i64) -> String {
    std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()]).unwrap().into()
}

pub(crate) fn repeated(plan: &Plan, parent: Option<exact_plan::NodesId>, arm: Option<exact_plan::ArmsId>) -> bool {
    let node = |id: Option<exact_plan::NodesId>| id.map_or(0, |n| n.0+1);
    let region = |id: Option<exact_plan::ArmsId>| id.map_or(0, |n| n.0+1+u32::try_from(plan.nodes.len()).unwrap());
    let mut edges = Vec::new();
    for row in plan.nodes.iter() {
        edges.extend_from_slice(&node(row.parent).to_le_bytes());
        edges.extend_from_slice(&region(row.arm).to_le_bytes());
        edges.push(0);
    }
    for row in plan.arms.iter() {
        let r = &plan.regions[row.region.0 as usize];
        edges.extend_from_slice(&node(r.parent).to_le_bytes());
        edges.extend_from_slice(&region(r.arm).to_le_bytes());
        edges.push(u8::from(r.kind == exact_plan::RegionKind::Each));
    }
    match k::web_census_repeated(&edges,node(parent),region(arm)).unwrap() {
        0 => false,
        1 => true,
        code => panic!("invalid region graph {code}"),
    }
}

pub(crate) fn account_refusal(name: &str, range: Option<exact_diag::Range>) -> Diagnostic {
    let mut dst = vec![0;name.len()+80];
    let n = k::web_census_account(name.as_bytes(),&mut dst).unwrap();
    let mut diagnostic = refusal(STATIC,census_text(&dst,n),contract::WEB_FIX);
    diagnostic.range = range;
    diagnostic
}

pub(crate) fn compile_refusal(e: contract::CompileError, entry: &Path, app: &Path) -> Diagnostic {
    let key = k::web_census_compile_refusal(e.id.as_bytes(),e.message.as_bytes(),
        contract::WEB_FIX.as_bytes(),contract::WEB_PATHS.as_bytes()).unwrap();
    let offset = key as u32 as usize;
    let mut d = match key >> 32 {
        0 => return crate::diagnostic::compiler_refusal(e,entry,app),
        1 => return refusal(STATIC,&e.message[..offset],contract::WEB_FIX),
        2 => return refusal(STATIC,&e.message[..offset],contract::WEB_PATHS),
        3 => account_refusal(&e.message[offset..],None),
        _ => panic!("invalid compiler error input"),
    };
    let file = e.file.as_deref().unwrap_or(entry);
    if let Ok(text) = std::fs::read_to_string(file) {
        let start = usize::try_from(k::web_census_line(text.as_bytes(),e.span.line).unwrap()).unwrap();
        d.range = Some(exact_diag::Range::in_text(
            file.strip_prefix(app).unwrap_or(file).to_string_lossy(),
            &text, start + e.span.col.saturating_sub(1) as usize,
            start + e.span.end_col.saturating_sub(1) as usize));
    }
    d
}

pub(crate) fn authored_data(manifest: &serde_json::Value) -> Result<(), Box<Diagnostic>> {
    if let Some(words) = manifest["data"].as_array() {
        for word in words.iter().filter_map(serde_json::Value::as_str) {
            let mut dst = vec![0;word.len()+80];
            let n = k::web_census_data(word.as_bytes(),&mut dst).unwrap();
            if n != 0 {
                return Err(refusal(crate::diagnostic::INPUT,census_text(&dst,n),
                    "Rename the word in app.json and Contract").into());
            }
        }
    }
    Ok(())
}

fn reject(requirement: &str, source: Option<Source<'_>>, map: &contract::SourceMap, app: &Path) -> Diagnostic {
    let (tag,site,name,range) = match source {
        Some(Source::Node(id)) => (1,id,"",provenance::range(map,id,app).map(Some)),
        Some(Source::Declaration(name)) => (2,0,name,provenance::declared(map,name,app)),
        None => (0,0,"",Ok(None)),
    };
    let err = range.as_ref().err().map(String::as_str).unwrap_or_default();
    let mut dst = vec![0;name.len()+requirement.len()+err.len()+40];
    let n = k::web_census_reject(tag,site.try_into().unwrap(),name.as_bytes(),requirement.as_bytes(),
        err.as_bytes(),range.is_err(),&mut dst).unwrap();
    let mut d = refusal(STATIC,census_text(&dst,n),
        "Remove the named requirement, or build this route with an emitter that supports active regions")
        .expected("A route whose complete state settles at build time")
        .actual(requirement);
    d.range = range.ok().flatten();
    d
}

pub(crate) fn omit_native_hatch_props(plan: &mut exact_plan::Plan) {
    use crate::projection::props;
    let mut rows = Vec::new();
    let mut kinds = Vec::new();
    let mut ends = Vec::new();
    for node in plan.nodes.iter() {
        for id in node.bindings.iter() {
            let binding = plan.binding(id);
            let kind = if props::hatch(&binding) {
                let word = props::hatch_word(plan,binding.expr);
                k::web_census_hatch(true,word.is_some(),word.is_some_and(|w| plan.handles_hatch(w,"web"))).unwrap() as u8
            } else if binding.kind==exact_plan::BindingKind::Prop && binding.id==exact_kernel_style::PropId::NativeViewProps as u16 {
                4
            } else { 0 };
            kinds.push(kind);
            rows.push((id,binding));
        }
        ends.push(u32::try_from(rows.len()).unwrap());
    }
    let mut source = vec![0;rows.len()];
    let n = k::web_census_replacements(&kinds,&ends,!plan.hatches.is_empty(),&mut source).unwrap();
    assert!(n>=0);
    for (i,ordinal) in source.into_iter().enumerate() {
        if ordinal!=0 {
            plan.bindings.to_mut()[rows[i].0.0 as usize] = rows[ordinal as usize-1].1;
        }
    }
}
