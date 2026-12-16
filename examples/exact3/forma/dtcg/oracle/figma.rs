fn readings(files:&[(&str,&str)]){
    mode_input(files,"tokens",&[]);
    let docs:Vec<_>=files.iter().map(|(k,s)|(k.to_string(),s.to_string())).collect();
    let input=file_list(files);
    let run=|limit|crate::budget::measured(limit,||crate::import::dtcg::sample_read(&docs));
    let (_,cost)=run(1000000);
    let mut limits=vec![0,1,cost.saturating_sub(1),cost,1000000];
    limits.sort();
    limits.dedup();
    for limit in limits {
        let (mut b,spent)=run(limit);
        b.extend(spent.to_le_bytes());
        wire(16,&input,&limit.to_le_bytes(),&b);
    }
}

fn figma_inputs(){
    let a=r##"{"x":{"$type":"color","$value":"#123"},"z":{"$ref":"#/x"}}"##;
    let b=r##"{"x":{"value":"blue","type":"color"}}"##;
    let c=r##"{"$type":"dimension","n":{"$value":{"unit":"px","value":16}}}"##;
    let bad=r##"{"x":{"$extends":"{missing}"}}"##;
    readings(&[]);
    readings(&[("Mix.Zulu",c),("Mix.amber",a),("Mix.blue",b)]);
    readings(&[("one",a)]);
    readings(&[("one.jsOn",a),("x/a.json",b)]);
    readings(&[("one.json","[]"),("a.b.c.json","{}"),("one.json","null")]);
    readings(&[("Scale.Medium.json",b),("Scale.Big.json",a),("base.json",c)]);
    readings(&[("A.Brand.Gold.json",b),("A.Brand.Gray.json",a),("One.Default.json",c),("Colors.Light.json",a),("Colors.Dark.json",b)]);
    readings(&[("d/Brand.A.json",a),("d/Brand.C.json",b),("e/Brand.A.json",c)]);
    readings(&[("a.Light",b),("a.DARK",c),("b. light ",a),("b.Dark",b)]);
    readings(&[("X.light",a),("X.Dark",b),("X.other",c),("Y.X",b),("Y.X",a)]);
    readings(&[("A.A!",a),("A.A?",b),("a.A?",c),("a.1",a),("a.2",b)]);
    readings(&[("1.#",a),("1. ",b),("blue/.name.JSON",c),("x.",a)]);
    readings(&[("Z.2",b),("A.1",a),("Z.1",c),("A.2",b),("Z.3",a),("base",b)]);
    readings(&[("1.x.青",c),("1.x.雪",b),("ß.z",a),("ß.w",c)]);
    readings(&[("bad.json","{")]);
    readings(&[("first.json",bad),("later.json","{")]);
    readings(&[("mode.b.json",bad),("base",bad),("mode.a.json",bad)]);
    readings(&[("Z.b",bad),("A.z",bad),("A.a",bad)]);
}
