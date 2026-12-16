pub(crate) fn proposal_input(
    decl:&Token,under:&[&str],tuples:&[(Modes,[String;2])],
    base_of:&dyn Fn(&Modes)->Modes,
    changed:&dyn Fn(&str)->bool,
    want:&dyn Fn(&str)->Option<String>,
)->Value{
    let sources=(0..=decl.whens.len()).map(|i|{
        let (pairs,value)=if i==0{(&[][..],&decl.value.value)}else{
            let w=&decl.whens[i-1];(w.conds.as_slice(),&w.value.value)
        };
        let v=value.trim();
        let [a,b]=sides_of(v).unwrap_or_else(||[v.into(),v.into()]);
        json!([pairs,a,b])
    }).collect::<Vec<_>>();
    let rows=tuples.iter().map(|(m,names)|{
        let side=|name:&str,dark:bool|{
            let id=branch(decl,under,m,dark).map_or(0,|i|i+1);
            let moved=changed(name);
            json!([name,id,moved,moved.then(||want(name)).flatten()])
        };
        let base=base_of(m);
        let light=tuples.iter().find(|(p,_)|*p==base).map_or(&names[0],|(_,pair)|&pair[0]);
        json!([m,side(&names[0],false),side(&names[1],true),side(light,false)])
    }).collect::<Vec<_>>();
    json!([under,sources,rows])
}
