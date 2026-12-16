fn trees(){
    let compare=|a:Value,b:Value|{
        let result=compare_tree_maps("tree",&a,&b);
        let reply=match result {
            Ok((items,paired))=>json!([items,paired]),
            Err(e)=>json!(e.to_string()),
        };
        println!("{}",json!(["trees",a,b,reply]));
    };
    let good=json!({"1":[{"a":1,"c":2},{}],"2":[{"a":2},{}]});
    for sample in [
        json!(null),json!({}),json!({"2":[]}),json!({"1":[],"3":[]}),
        json!({"1":false,"2":[]}),json!({"1":[{},{}],"2":false}),
        json!({"1":[],"2":[]}),json!({"1":[null,{}],"2":[]}),
        json!({"1":[{},{}],"2":[{},false]}),good.clone(),
        json!({"1":[{"c":2},{"b":3}],"2":[{"a":1},{"b":4}]}),
        json!({"1":[{"a":2,"b":1},{}],"2":[{"c":1},{}]}),
    ] {
        compare(good.clone(),sample.clone());
        compare(sample,good.clone());
    }
    compare(json!({}),json!({}));
    compare(json!({"1":[]}),json!({"1":[]}));
    let mut seed=1245u32;
    for _ in 0..12 {
        let mut side=||{
            let mut obj=json!({});
            for i in 1..=3 {
                let mut nodes=vec![];
                for _ in 0..i {
                    let mut node=json!({});
                    for k in ["a","b","c"] {
                        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        if seed>>29!=0 {node[k]=json!(seed>>29);}
                    }
                    nodes.push(node);
                }
                obj[i.to_string()]=json!(nodes);
            }
            obj
        };
        compare(side(),side());
    }
}
