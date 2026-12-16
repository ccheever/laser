fn pen_input(file:&str,text:&str,prefix:&str){
    let run=|limit|crate::budget::measured(limit,||crate::import::dtcg::pen::sample(file,text,prefix,limit));
    let (_,cost)=run(1_000_000);
    let mut limits=vec![0,text.len() as u64,cost/2,cost.saturating_sub(1),cost,1_000_000];
    limits.sort();
    limits.dedup();
    for limit in limits{
        let mut x=limit.to_le_bytes().to_vec();
        field(&mut x,file);
        x.extend(prefix.as_bytes());
        let (result,spent)=run(limit);
        let mut out=match result{
            Ok(data)=>data,
            Err(d)=>{
                assert_eq!(d.len(),1);
                let mut err=vec![];
                u(&mut err,1);u(&mut err,d[0].line);u(&mut err,d[0].col);
                field(&mut err,d[0].id);
                field(&mut err,&d[0].message);
                err
            }
        };
        out.extend(spent.to_le_bytes());
        assert!(out.len()<=8192);
        wire(21,text.as_bytes(),&x,&out);
    }
}

fn pen_inputs(){
    let doc=|text:&str|pen_input("x.pen",text,"pen");
    let section=|s:&str|doc(&format!(r#"{{"version":"2.21",{s}}}"#));
    for raw in ["","{","{bad","[]","false","123","-9","null","3.14",r#""a""#,"{}",r#"{"version":"3.7"}"#,r#"{"version":2}"#,
        r#"{"version":"3","version":"2.1","variables":{},"imports":{},"children":true}"#]{
        doc(raw)
    }
    for name in ["themes","variables","imports"]{
        for ty in ["[]","true","null","1",r#""abc""#]{
            section(&format!(r#""{name}":{ty}"#));
        }
    }
    for s in [
        r#""themes":{}, "variables":{}"#,
        r#""themes":{"Brand":[]}"#,
        r#""themes":{"Z":["a",null]}"#,
        r#""themes":{"Z":"a"}"#,
        r#""themes":{"Tone":["light","dark"],"Brand":["B","A"],"Color":["dark","default"]}"#,
        r##""themes":{"Tone":[" Dark ","DEFAULT"],"Brand":["B","A"],"Size":["L","S"]},"variables":{"fg":{"type":"color","value":[{"value":"#111","theme":{"Tone":" Dark ","Brand":"B","Size":"L"}},{"value":"#222","theme":{"Brand":"A"}},{"value":"#abc","theme":{"Tone":"default","oops":"x","Brand":"A"}}]}}"##,
        r#""variables":{"n":{"type":"number","value":1},"s":{"type":"string","value":"Hello"},"a":{"type":"boolean","value":false},"x":{"value":123},"z":{"type":"shadow","value":{"x":"red"}}}"#,
        r#""imports":{"pkg":"other.pen","name":false,"name":{"name":1}},"children":[{},false,null]"#,
        r#""variables":{"a":{"type":"string","value":["bad"]},"b":{},"a":{"type":"number","value":2},"s":{"value":[]},"z":{"type":"string","value":[{},1,{"theme":false,"value":"X"},{"value":"ok"}]}}"#,
        r#""variables":{"a":{"type":"number","value":"$b"},"b":{"type":"number","value":"$c"},"c":{"type":"number","value":4}},"children":[{"gap":"$a","padding":["$c","$a"],"type":"frame"}]"#,
        r#""variables":{"a":{"type":"number","value":"$b"},"b":{"type":"number","value":"$c"},"c":{"type":"number","value":"$a"}},"children":[{"gap":"$a","opacity":"$b","fontSize":"$c","type":"frame"},{"gap":"$b","theme":{"opacity":"$c"}}]"#,
        r#""variables":{"n":{"type":"number","value":"$n"},"s":{"type":"string","value":"Inter"},"t":{"type":"string","value":"Hi"}},"children":{"type":"text","fontFamily":"$s","content":"$t","gap":"$n"}"#,
        r#""variables":{"a":{"type":"color","value":"$missing"},"b":{"type":"number","value":"$a"},"c":{"type":"boolean","value":"$a{b"},"d":{"type":"string","value":" {lit} "},"n":{"type":"number","value":"bar"},"v":{"type":"number","value":{"$ref":"$a"}}}"#,
        r#""variables":{"u":{"type":"UNKNOWN","value":"$a"},"v":{"type":"number","value":"$u"},"a":{"type":"number","value":"{v}"}}"#,
        r#""variables":{"first":{"type":"number","value":2}},"variables":{"last":{"type":"number","value":4}},"imports":{"B":"b.pen","A":"a.pen"}"#,
        r#""themes":{"axis":["on","off"]},"variables":{"n":{"type":"number","value":[{"theme":{"axis":"on"},"value":-2.5},{"theme":{"axis":"off"},"value":8}]}},"children":[{"gap":"$n"}]"#,
        r#""variables":{"f":{"type":"string","value":"Georgia"}},"children":[{"fontFamily":"$f","content":"$f","type":"text"}]"#
    ]{section(s)}
    for children in [
        r#"[{"type":"frame","gap":"$n","padding":{"top":"$n","left":"$n","wat":"$n"},"opacity":"$n","theme":{"gap":"$n"}}]"#,
        r#"[{"type":"frame","strokeWidth":{"top":"$n","right":"$n"},"cornerRadius":{"topLeft":"$n","bottomRight":"$n"}}]"#,
        r#"[{"type":"gradient","colors":[{"color":"red","position":"$n"}],"width":"$n"},{"position":"$n"}]"#,
        r#"[{"type":"shadow","offset":{"x":"$n","y":"$n"},"blur":"$n"},{"type":"frame","offset":{"x":"$n"}}]"#,
        r#"[{"type":"frame","metadata":{"key":"$n","gap":"$n"},"uniforms":{"theme":"$n"}},{"gap":"$n"}]"#,
        r#"[{"descendants":{"child":{"gap":"$n","metadata":{"gap":"$n"}},"gap":"$n","type":"$n","theme":{"width":"$n"}}}]"#,
        r#"[{"inputs":{"foo":"$n","bar":"$n"}},{"id":"$n","position":"$n","name":"$n","layout":"$n"}]"#,
        r#"[{"type":"node","gap":"$n","opacity":"$n","width":"$n","unknown":"$n","height":"$n","innerRadius":"$n"}]"#
    ]{
        section(&format!(r#""variables":{{"n":{{"type":"number","value":7}}}},"children":{children}"#))
    }
    let name="名".repeat(129);
    let string="x".repeat(1025);
    let long="v".repeat(4097);
    for contents in [
        serde_json::json!({"version":"2.21","themes":{name.clone():["a"]}}),
        serde_json::json!({"version":"2.21","themes":{"axis":[name.clone()]}}),
        serde_json::json!({"version":"2.21","variables":{name.clone():{"type":"string","value":"abc"},"alias":{"type":"string","value":format!("${name}")}}}),
        serde_json::json!({"version":"2.21","variables":{"k":{"type":"string","value":string}}}),
        serde_json::json!({"version":"2.21","variables":{"k":{"type":"string","value":long}}}),
        serde_json::json!({"version":"2.21","variables":{"k":{"value":[{"value":["f(".repeat(33)]}]}}}),
        serde_json::json!({"version":"2.21","themes":{"t":vec!["v";65]}}),
    ]{doc(&contents.to_string())}
    let axes:std::collections::BTreeMap<_,_>=(0..17).map(|i|(format!("axis{i}"),["a","b"])).collect();
    doc(&serde_json::json!({"themes":axes,"version":"2.21"}).to_string());
    pen_input("x.pen","{}",&name);
    pen_input(&name,r#"{"version":"2.x","variables":{"n":{"value":1,"type":"number"}}}"#,"app");
}
