fn host_schema(source:&str, fields:&[(&str,TypeKind)]) -> (Plan,String) {
    let mut b=PlanBuilder::new(0,0);
    let mut wire=(u32::try_from(fields.len()).unwrap()).to_le_bytes().to_vec();
    let mut types=vec![];
    for &(name,kind) in fields {
        wire.push(kind as u8);
        wire.extend((u32::try_from(name.len()).unwrap()).to_le_bytes());
        wire.extend(name.as_bytes());
        wire.extend(0u32.to_le_bytes());
        let ty=if kind==TypeKind::List {
            let t=b.primitive(TypeKind::String);
            b.list(t)
        } else {b.primitive(kind)};
        types.push((name,ty));
    }
    let ty=b.record("Facts",&types);
    b.source(source,&[],ty);
    b.resource("facts",source,&[],ty,None);
    (b.plan().clone(),kbytes(&wire))
}

fn facts() {
    use TypeKind::{Bool as B,Number as N,String as S,List as L};
    use exact_plan::page::Page;
    let mut f=host::HostFacts::default();
    let (p,s)=host_schema("exactPage",&[("hasFocus",B),("visibilityState",S),("onLine",B),("navigationType",S),("frozen",B),("persisted",B),("restores",N),("canOpenFiles",B),("canShare",B),("canShareFiles",B),("canSharePictures",B),("iframePartition",B)]);
    for (i,bits) in [0u32,1,2,16,32,64,1024,65536,u32::MAX].into_iter().enumerate() {
        let page=Page::from_bits(bits);
        f.window_page=Some(page);
        let row=&p.resources[0];
        let expected=host::reads_window(&p,row,Some((Page::default(),page)));
        let init=format!("\tif cd_host_reads_window(source: b\"exactPage\", schema: {s}, changed: true, old: 0, next: {bits})!={expected}: return false\n");
        answer(&format!("window_{i}"),&init,&format!("cd_project_page(schema: {s}, platform: b\"macos\", window: b\"\", bits: {bits}, edit dst: dst.as_mut_slice())"),host::project_page(&p,row,&f));
    }
    let (p,s)=host_schema("exactTime",&[("epochAtZero",N),("utcOffset",N),("seed",N),("locale",S),("formatLocale",S),("resolvedLocale",S),("timeZone",S)]);
    f.utc_offset=-8.;
    for (i,format) in ["","en-GB"].into_iter().enumerate(){
        f.format_locale=format.to_string();
        answer(&format!("time_{i}"),"",&format!("cd_project_time(schema: {s}, locale: b\"en-US\", format: b\"{format}\", resolved: b\"en-US\", zone: b\"UTC\", epoch: 0, offset: {}, seed: 0, edit dst: dst.as_mut_slice())",f.utc_offset.to_bits()),host::project(&p,&p.resources[0],&f));
    }
    let (p,s)=host_schema("exactDelivery",&[("stream",S),("seq",N),("embeddedSeq",N),("staged",B),("sunset",S),("compatibilityId",S),("version",S),("buildNumber",S),("interpreted",L)]);
    f.delivery.interpreted=vec!["a".into(),"é".into()];
    f.delivery.seq=9007199254740993;
    f.delivery.staged=true;
    answer("delivery","",&format!("cd_project_delivery(schema: {s}, stream: b\"embedded\", sunset: b\"\", compatibility: b\"\", version: b\"\", build: b\"\", interpreted: {}, seq: {}, embedded: 0, staged: true, maximum: 0, edit dst: dst.as_mut_slice())",kbytes(&[2,0,0,0,1,0,0,0,97,2,0,0,0,195,169]),f.delivery.seq),host::project(&p,&p.resources[0],&f));
}
fn activities() {
    use TypeKind::{Bool as B,List as L};
    let (p,_)=host_schema("exactActivities",&[("activities",L),("linked",B),("frequentPushesEnabled",B)]);
    let mut f=host::HostFacts::default();
    f.activities_linked=true;
    let (types,fields,names)=tables(&p);
    let init=array("types",&types)+&array("fields",&fields);
    for (i,text) in [None,Some("{}"),Some(r#"{"activities":["abc"],"linked":false,"frequentPushesEnabled":true}"#),Some(r#"{"activities":[false],"frequentPushesEnabled":false}"#)].into_iter().enumerate(){
        f.activities_json=text.map(str::to_string);
        answer(&format!("activities_{i}"),&init,&format!("cd_project_activities(text: {}, types: types.as_slice(), fields: fields.as_slice(), names: {}, root: {}, absent: {}, linked: true, edit dst: dst.as_mut_slice())",kbytes(text.unwrap_or_default().as_bytes()),kbytes(&names),p.resources[0].ty.0,text.is_none()),host::project(&p,&p.resources[0],&f));
    }
}
