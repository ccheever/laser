// Host containers only. The route and retention consumers still take Value.
fn route_json_fields<'a>(values:impl IntoIterator<Item=&'a str>)->(String,Vec<u32>){
    let mut text=String::new();
    let mut ends=vec![0];
    for s in values {text.push_str(s);ends.push(text.len().try_into().unwrap());}
    (text,ends)
}

fn url_json(name:&str,pattern:&str,parent:Option<u32>,missing:bool)->String {
    let mut spans=vec![0;k::loan_size(pattern.len()+1,3)];
    k::write("url_row",name.len()+pattern.len()*2+128,|dst|{
        let mut heap=vec![0;k::loan_size(dst.len(),12)];
        let mut request=vec![0;dst.len()];
        let mut answer=vec![0;dst.len()];
        let mut spell=vec![0;dst.len()];
        k::web_routing_url(name.as_bytes(),pattern.as_bytes(),parent.unwrap_or_default(),
            missing as u32 | (parent.is_some() as u32)<<1,&mut spans,&mut heap,
            &mut request,&mut answer,&mut spell,dst)
    }).unwrap()
}

fn key_json(text:&str,ends:&[u32],rows:&[u32],expanded:bool,private:bool)->String {
    k::write("record_key",text.len()+rows.len()*16+48,|dst|
        k::web_routing_record(text.as_bytes(),ends,rows,expanded as u32|(private as u32)<<1,dst)).unwrap()
}

fn manifest_json(rows:&[String])->Vec<u8>{
    if rows.iter().map(String::len).sum::<usize>()+rows.len()+2>k::WINDOW {
        return k::list_chunks(rows,k::WINDOW).unwrap()
    }
    let (text,ends)=route_json_fields(rows.iter().map(String::as_str));
    k::write("manifest_list",text.len()+rows.len()+2,|dst|
        k::web_routing_list(text.as_bytes(),&ends,dst)).unwrap().into_bytes()
}

pub(crate) fn url_row(plan:&Plan,r:&exact_plan::RoutesRow)->serde_json::Value{
    let s=url_json(plan.str(r.name),plan.str(r.pattern),r.parent.map(|p|p.0),r.notfound);
    serde_json::from_str(&s).unwrap()
}

fn record_key(plan:&Plan)->serde_json::Value {
    let mut rows=vec![];
    let mut fields=vec![];
    for r in &plan.routes {
        rows.extend([r.parent.map_or(0,|p|p.0),bits(&[r.tab,r.notfound,r.parent.is_some()])]);
        fields.extend([plan.str(r.name),plan.str(r.pattern)]);
    }
    fields.extend(plan.query_params.iter().map(|q|plan.str(q.name)));
    let (text,ends)=route_json_fields(fields);
    let json=key_json(&text,&ends,&rows,expanded(plan),private_paths(plan));
    serde_json::from_str(&json).unwrap()
}
