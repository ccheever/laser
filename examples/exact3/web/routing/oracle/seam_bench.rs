// Time the new row boundaries separately from the full page worker.
fn routing_pairs(){
    use std::{hint::black_box, time::Instant};
    fn pair<T:std::fmt::Debug+PartialEq>(label:&str,rust:impl Fn()->T,laser:impl Fn()->T){
        assert_eq!(rust(),laser());
        let iterations=if label.starts_with("window_"){2}else{500};
        let time=|f:&dyn Fn()->T|{
            let t=Instant::now();
            for _ in 0..iterations {black_box(f());}
            t.elapsed().as_nanos()/iterations
        };
        for i in 0..16 {
            let (r,k)=if i%2==0 {(time(&rust),time(&laser))}else{let k=time(&laser);(time(&rust),k)};
            let repeat=time(&rust);
            if i>0 {println!("{label} {r} {k} {repeat}");}
        }
    }
    let pattern="/a b/:a/:b/:a";
    pair("url",||url_expected("r",black_box(pattern),Some(0),false),
         ||serde_json::from_str(&adapter::url_json("r",black_box(pattern),Some(0),false)).unwrap());
    pair("record",||json!([[["r",black_box(pattern),0,false,false]],["q"],true,1]),
         ||{
             let (fields,ends)=adapter::route_json_fields(["r",black_box(pattern),"q"]);
             serde_json::from_str(&adapter::key_json(&fields,&ends,&[0,4],true,true)).unwrap()
         });
    let table=exact_route::Table{routes:vec![
        exact_route::Route{name:"old".into(),pattern:"/:b/:p".into(),parent:None,tab:false,notfound:false,allowed_values:None},
        exact_route::Route{name:"r".into(),pattern:pattern.into(),parent:None,tab:false,notfound:false,allowed_values:None}]};
    let pool=format!("old/:b/:pr{pattern}");
    let strs=[0,3,3,6,9,1,10,pattern.len() as u32];
    let rows=[0,1,0,1,2,3,0,2];
    pair("resolve",||{
        let t=black_box(&table);
        t.routes.iter().position(|r| !r.notfound && r.name=="r").map(|i|(i,own_params(t,i)))
    },||adapter::resolve_rows(true,"r",black_box(pool.as_bytes()),&strs,&rows,&[1,2]));

    let data="x".repeat(k::WINDOW-2);
    let raw=format!(" /{data}\\a?query\\ #end");
    pair("window_href",||href(true,black_box(&raw)).unwrap(),||{
        let (base,mode,at,_)=k::link_chunks(black_box(&raw),true,true,k::WINDOW).unwrap();
        let mut result=format!("{}{base}",["","C","A"][mode]);
        result.push_str(&raw[at..]);
        result
    });
    let source=format!("{data}/*a{{*/yes/*}}else{{*/no/*}}a*/");
    pair("window_template",||select_template(black_box(&source),"a",true),
         ||k::cut_chunks(black_box(&source),"a",true,None,k::WINDOW).unwrap());
    let values=[json!({"pattern":data}),json!({"pattern":"雪"})];
    pair("window_list",||serde_json::to_vec(black_box(&values)).unwrap(),
         ||k::list_chunks(&black_box(&values).each_ref().map(ToString::to_string),k::WINDOW).unwrap());
    let files:Vec<_>=(0..512).map(|i|format!("r{i}/index.html")).collect();
    let (pool,ends)=adapter::route_json_fields(files.iter().map(String::as_str));
    let needle="r511/index.html";
    pair("duplicate",||black_box(&files).iter().position(|f|f==needle).map_or(0,|n|n as i64+1),
         ||k::web_routing_duplicate(needle.as_bytes(),black_box(pool.as_bytes()),&ends).unwrap());
}
