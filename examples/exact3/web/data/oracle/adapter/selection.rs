fn name_rows<'a, 'b>(exports: impl Iterator<Item=&'a String>, sources: impl Iterator<Item=&'b str>)->(Vec<u8>,Vec<u32>){
    let mut store=Vec::new();
    let mut spans=Vec::new();
    let mut add=|s:&str| {
        spans.extend([store.len() as u32,s.len() as u32]);
        store.extend_from_slice(s.as_bytes());
    };
    for s in exports {add(s)}
    for s in sources {add(s)}
    (store,spans)
}

pub(crate) fn page_calls(plan:&Plan)->bool {
    let exports=&plan.facts.app_module.exports;
    let (store,spans)=name_rows(exports.iter(),plan.resource_pages.iter().map(|p|plan.str(plan.resource(p.resource).source)));
    k::web_data_page_calls(&store,&spans,exports.len() as u32).unwrap()==1
}

