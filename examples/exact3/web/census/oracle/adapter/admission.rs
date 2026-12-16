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

fn finding(kind:u32, msg:&str, fix:&str, range:Option<&exact_diag::Range>) -> Diagnostic {
    use crate::census_issue::{decode,issue,update};
    decode(&update(issue(kind,msg,fix),None,range,false))
}

pub(crate) fn account_refusal(name: &str, range: Option<exact_diag::Range>) -> Diagnostic {
    let mut dst = vec![0;name.len()+80];
    let n = k::web_census_account(name.as_bytes(),&mut dst).unwrap();
    finding(2,&census_text(&dst,n),contract::WEB_FIX,range.as_ref())
}

pub(crate) fn compile_refusal(e: contract::CompileError, entry: &Path, app: &Path) -> Diagnostic {
    let key = k::web_census_compile_refusal(e.id.as_bytes(),e.message.as_bytes(),
        contract::WEB_FIX.as_bytes(),contract::WEB_PATHS.as_bytes()).unwrap();
    let offset = key as u32 as usize;
    match key >> 32 {
        1 => return finding(2,&e.message[..offset],contract::WEB_FIX,None),
        2 => return finding(2,&e.message[..offset],contract::WEB_PATHS,None),
        0 | 3 => (),
        _ => panic!("invalid compiler error input"),
    }
    let file = e.file.as_deref().unwrap_or(entry);
    let read = std::fs::read(file);
    let ok = read.is_ok();
    let text = read.unwrap_or_default();
    let path = file.as_os_str().as_encoded_bytes();
    let app = app.as_os_str().as_encoded_bytes();
    let mut name = vec![0;crate::census_issue::capacity(3*path.len())];
    let span = e.span;
    if key>>32==0 {
        let mut dst=vec![0;crate::census_issue::capacity(1024+6*(e.id.len()+2*e.message.len()+name.len()))];
        let n=k::web_census_compiler(e.pass.as_bytes(),e.id.as_bytes(),e.message.as_bytes(),
            app,path,&text,ok,span.line,span.col,span.end_col,&mut name,&mut dst).unwrap();
        return crate::census_issue::decode(&dst[..usize::try_from(n).unwrap()]);
    }
    let mut row=[0;4];
    let n=k::web_census_account_location(app,path,&text,ok,span.line,span.col,span.end_col,
        &mut row,&mut name).unwrap();
    let range=(n!= -4).then(|| exact_diag::Range {
        file:census_text(&name,n), start:row[0] as usize, end:row[1] as usize,
        line:row[2] as usize, column:row[3] as usize,
    });
    account_refusal(&e.message[offset..],range)
}

pub(crate) fn authored_data(manifest: &serde_json::Value) -> Result<(), Box<Diagnostic>> {
    if let Some(words) = manifest["data"].as_array() {
        for word in words.iter().filter_map(serde_json::Value::as_str) {
            let mut dst = vec![0;word.len()+80];
            let n = k::web_census_data(word.as_bytes(),&mut dst).unwrap();
            if n != 0 {
                return Err(finding(3,&census_text(&dst,n),"",None).into());
            }
        }
    }
    Ok(())
}

fn reject(requirement: &str, source: Option<Source<'_>>, map: &contract::SourceMap, app: &Path) -> Diagnostic {
    reject_site(requirement,source,map,app,false)
}
fn reject_site(requirement: &str, source: Option<Source<'_>>, map: &contract::SourceMap, app: &Path, viewport:bool) -> Diagnostic {
    let (tag,site,name,range) = match source {
        Some(Source::Node(id)) => (1,id,"",provenance::range(map,id,app).map(Some)),
        Some(Source::Declaration(name)) => (2,0,name,provenance::declared(map,name,app)),
        None => (0,0,"",Ok(None)),
    };
    let err = range.as_ref().err().map(String::as_str).unwrap_or_default();
    let mut dst = vec![0;name.len()+requirement.len()+err.len()+40];
    let n = k::web_census_reject(tag,site.try_into().unwrap(),name.as_bytes(),requirement.as_bytes(),
        err.as_bytes(),range.is_err(),&mut dst).unwrap();
    use crate::census_issue::{decode,issue,fields};
    let text=census_text(&dst,n);
    let raw=issue(5,if viewport {requirement} else {&text},"");
    decode(&fields(raw,Some(requirement),range.ok().flatten().as_ref(),false,4))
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

fn census_quoted<'a>(words: impl IntoIterator<Item=&'a str>) -> String {
    let mut store=Vec::new();
    let mut spans=Vec::new();
    for word in words {
        spans.extend([u32::try_from(store.len()).unwrap(),u32::try_from(word.len()).unwrap()]);
        store.extend_from_slice(word.as_bytes());
    }
    let mut dst=vec![0;store.len()+2*spans.len()];
    loop {
        let n=k::web_census_quoted(&store,&spans,&mut dst).unwrap();
        if n!= -1 { return census_text(&dst,n); }
        let next=dst.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next>dst.len());
        dst.resize(next,0);
    }
}
