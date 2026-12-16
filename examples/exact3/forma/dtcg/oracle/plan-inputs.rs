fn mode_input(files:&[(&str,&str)],prefix:&str,axes:&[(&str,&str,bool)]) {
    use crate::{At,Axis,Design,Vocab};
    let mut d=Design::default();
    for &(name,values,under_dark) in axes{
        d.axes.push(Axis{name:At{value:name.into(),line:1,col:1},under_dark,
            values:values.split_whitespace().map(String::from).collect()});
    }
    let docs:Vec<_>=files.iter().map(|(k,s)|(k.to_string(),s.to_string())).collect();
    let input=file_list(files);
    let design=crate::dpwire::design(&d,&Vocab::default());
    for (x,out) in crate::import::dtcg::sample_decisions(&docs,prefix,&d){wire(20,&input,&x,&out);}
    let run=|limit|crate::import::dtcg::sample_modes(&docs,prefix,&d,limit);
    let (_,cost)=run(1000000);
    let mut limits=vec![0,1,cost.saturating_sub(1),cost,1000000];
    limits.sort();
    limits.dedup();
    for limit in limits{
        let mut x=limit.to_le_bytes().to_vec();
        field(&mut x,prefix);
        x.extend(&design);
        let (mut result,spent)=run(limit);
        result.extend(spent.to_le_bytes());
        wire(19,&input,&x,&result);
    }
}

fn mode_inputs(){
    decision_inputs();
    let one=r##"{"a":{"$type":"color","$value":"#345"},"a.b":{"$value":"aa"},"w":{"$value":"x"}}"##;
    let two=r##"{"a":{"b":{"$value":"red"}},"x":{"$root":{"value":"red"}},"w":{"value":true}}"##;
    let three=r##"{"a":{"b":{"c":{"value":2}}},"z":false}"##;
    let collisions=r##"{"-":{"value":"one"},"A B":{"value":"one"},"A-B":{"value":"two"},"X":{"value":"three"},"x":{"value":"four"},"a..b":{"value":1},"1C":{"value":"x"},"$root":{"value":1}}"##;
    let first=r##"{"A-B":{"value":"two"},"s1C":{"value":"first"},"root":{"value":4}}"##;
    mode_input(&[("a",first),("b",collisions),("c",collisions)],"€-", &[]);
    mode_input(&[("a",collisions),("b",first)],"", &[]);
    mode_input(&[("one",one),("two",two),("three",three)],"p", &[]);
    mode_input(&[("one",three),("two",two),("three",one)],"p", &[]);
    mode_input(&[("one",two),("two",one),("three",three)],"p", &[]);
    mode_input(&[("one",one),("Tint.Dark.json",two),("Tint.Light.json",three),
        ("Brand.Loud.json",first),("Brand.Soft.json",collisions),("Size.A.json",one),("Size.Z.json",two)],"p", &[]);
    for name in ["scheme","color-scheme","contrast","BRAND","brand"]{
        let a=format!("{name}.B.json");
        let b=format!("{name}.C.json");
        let files=[(a.as_str(),one),(b.as_str(),two)];
        mode_input(&files,"x",&[]);
        mode_input(&files,"x",&[("brand","b c",true)]);
        mode_input(&files,"x",&[("brand","a b",false)]);
        mode_input(&files,"x",&[("bland","other",false),("brand","b c",false)]);
        mode_input(&files,"x",&[("brand","",false)]);
        mode_input(&files,"x",&[("brand","b q",false),("other","a b c d",false)]);
        mode_input(&files,"x",&[("brand","b c",false),("other","a b c d e f g h",false),("third","a b c d",false)]);
        mode_input(&files,"x",&[("brand","b z",false),("other","a b c d e f g h",false),("third","a b c d",false)]);
    }
    mode_input(&[("Brand.Loud.json",one),("Brand.loud.json",two)],"p",&[]);
    mode_input(&[("Brand.A.json",one),("Brand.B.json",two),("BRAND.A.json",two),("BRAND.B.json",three)],"p",&[]);
    let long=serde_json::json!({"a":{"$value":{"n":["yes", "x".repeat(4097)]}}}).to_string();
    mode_input(&[("a",&long)],"p",&[]);
    let deep=serde_json::json!({"y":{"$value":[["f(".repeat(33)]]}}).to_string();
    mode_input(&[("a",&deep)],"p",&[]);
}

fn decision_inputs(){
    let a=r##"{"$type":"color","c":{"$value":"#abc"},"z":{"$value":"{c}"},"x":{"$value":"{z}"},"w":{"$value":"{x}"}}"##;
    let b=r##"{"$type":"color","c":{"$value":"{x}"},"z":{"$value":"{c}"},"x":{"$value":"#111"},"w":{"$value":"{x}"}}"##;
    let c=r##"{"$type":"color","c":{"$value":"#ddd"},"x":{"$value":"#333"},"w":{"$value":"{x}"}}"##;
    let d=r##"{"$type":"color","c":{"$value":"#222"},"x":{"$value":"#456"},"z":{"$value":"{x}"}}"##;
    let n=r##"{"x":{"$value":2,"$type":"number"},"z":{"$value":"{x}"},"c":{"$type":"dimension","$value":"5px"},"w":{"$type":"string","$value":"hi"}}"##;
    let m=r##"{"x":{"$value":3,"$type":"number"},"z":{"$value":"{x}"},"c":{"$type":"fontWeight","$value":700},"w":{"$type":"number","$value":1}}"##;
    for second in [a,b,c,d,n,m]{
        mode_input(&[("Palette.Light.json",a),("Palette.Dark.json",second)],"brand",&[]);
        mode_input(&[("Palette.Light.json",n),("Palette.Dark.json",second)],"brand",&[]);
        mode_input(&[("Tone.Cool.json",a),("Tone.Warm.json",second)],"theme",&[]);
        mode_input(&[("base",a),("Tone.Cool.json","{}"),("Tone.Warm.json",b),
            ("Brand.A.json","{}"),("Brand.B.json",second),("Shape.X.json","{}"),("Shape.Y.json",d)],"app",&[]);
    }
    let unsupported=r##"{"x":{"$value":true,"$type":"boolean"},"z":{"$value":"{x}"},"q":{"$value":null},"w":{"$value":{"x":false,"k":[1,"a"]},"$type":"grid"},"bad":{"$value":"none","$type":"color"},"mod":{"$type":"gradient","$value":3,"$extensions":{"studio.tokens":{"modify":1}}}}"##;
    let refused=r##"{"$type":"color","a":{"$value":"{undefined}"},"b":{"$value":"{a}"},"abc":{"$value":"#112233"},"ABC":{"$value":"{abc}"},"aa":{"$value":"{bb}"},"bb":{"$value":"{aa}"}}"##;
    let quantities=r##"{"n":{"$type":"opacity","$value":0.5},"f":{"$type":"fontFamily","$value":["Arial","Georgia"]},"text":{"$type":"typography","$value":{"fontFamily":"Arial","fontSize":12,"lineHeight":2,"fontWeight":400}},"t":{"$type":"duration","$value":"-1s"},"weird":{"$type":"number","$value":true}}"##;
    let shadow=r##"{"x":{"$type":"shadow","$value":[{"color":"#345","offsetX":"0px","offsetY":"0px","blur":"3px"},{"color":"#aaa","offsetX":"1px","offsetY":"0px","blur":"3px"}]}}"##;
    for doc in [unsupported,refused,quantities,shadow]{
        mode_input(&[("doc.json",doc)],"a",&[]);
        mode_input(&[("A.One.json",doc),("A.Two.json",a)],"a",&[]);
    }
    mode_input(&[("base.json",n)],"bad prefix",&[]);
    mode_input(&[("base.json",a)],"bad prefix",&[]);
    mode_input(&[("base.json",a),("Size.A.json","{}"),("Size.B.json",b),
        ("Palette.Light.json",c),("Palette.Dark.json",d)],"p",&[]);
}
