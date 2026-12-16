// Time the new row boundaries separately from the full page worker.
fn routing_pairs(){
    use std::{hint::black_box, time::Instant};
    fn pair<T:std::fmt::Debug+PartialEq>(label:&str,rust:impl Fn()->T,laser:impl Fn()->T){
        assert_eq!(rust(),laser());
        let time=|f:&dyn Fn()->T|{
            let t=Instant::now();
            for _ in 0..500 {black_box(f());}
            t.elapsed().as_nanos()/500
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
}
