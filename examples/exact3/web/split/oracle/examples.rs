fn arm_source(library:&str)->Result<String,String> {
    let body=library.strip_prefix("function regionLibrary($c){").and_then(|s|s.strip_suffix('}'))
        .ok_or("The shared library does not open as one function")?;
    Ok(format!("export default function($c){{{body}}}"))
}

#[test]
fn web_split_examples() {
    use serde_json::json;
    use super::data_split;
    let mut cases=vec![];
    for rows in [vec![("α","</script>-->\u{2028}\u{2029}")],vec![],vec![("notes","regions/a.js")],vec![("item","regions/b.js"),("α\"","regions/c.js")]] {
        cases.push(json!(["boot",rows,data_split::boot("regions/r.js",&rows)]));
    }
    for (a,b) in [
        ("let x=1;f(x++);","let x=1;g(x);"),
        ("const q=2;let x;f(q,x);","const q=2;let x;g(x=3);"),
        ("function f(){return {x}}let x=1;f();","function f(){return {x}}let x=2;f();"),
        ("function f(){return x()}function x(){return 1}f()","function f(){return x()}function x(){return 2}f()"),
        ("function f(){x++}let x=g();f()","function f(){x++}let x=h();f()"),
        ("let x;({x}=o);","let x;g(x);"),
        ("const a=1;function f($c){}","const a=1;"),
        ("function f(){regionLoads()}","function f(){regionLoads()}"),
        ("const a=1;","const a=1;"),
        ("let x;let y;f({x},y());","let x;let y;g({y},x());"),
        ("const a=1;f(a);","const a=1;"),
        ("function f(){x()}let x;","function f(){x()}"),
        ("const a=1,b=2;g(b,a)","const a=1,b=2;f(a)"),
        ("let a=0;function f(){a++}g(f,a)","let a=0;function f(){a++}g(a=1)"),
        ("const y=1;function f(){let x;({x}=o)}","const y=1;function f(){let x;({x}=o)}"),
    ] {
        let modules=BTreeMap::from([("a",format!("{HEAD}{a}}}")),("b",format!("{HEAD}{b}}}"))]);
        let inputs=modules.values().map(|m| read(m).unwrap()).collect::<Vec<_>>();
        let reserved=["regionLoads"];
        let f=Facts::pack(&inputs,&reserved);
        let expected=share(&modules,&reserved).unwrap().map(|(lib,m)|vec![lib,m["a"].clone(),m["b"].clone()]);
        cases.push(json!(["library",f.store,f.names,f.modules,f.statements,f.declared,f.uses,f.symbols,f.names_for(&reserved),expected]));
    }
    std::fs::write(std::env::var("SPLIT_EXAMPLES").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}

#[test]
fn web_split_arm_examples() {
    use serde_json::json;
    let mut cases=vec![];
    let mut seed=0xad1278u32;
    for (size,extra,call,global) in [
        (1024,"/*quote*/","",""),(1023,"","",""), (1024,"","",""), (1025,"","",""),
        (1024,"a();","",""), (1024,"","({x}=o);",""),
        (1024,"","x++;f();g({x});",""), (1024,"","h();","function h(){return 1}"),
        (1024,"","f();","let regionArm;"), (1024,"turn=other;","",""),
        (1024,"","x++;","let regionScope;"), (1024,"","","function f2(){a()}"),
        (1024,"r?b():0;","h();","function b(){h()}function h(){}"),
    ] {
        let head=format!("function a(){{{call}return '");
        let mut padding=String::new();
        for _ in 0..size-head.len()-2 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            padding.push((b'a'+(seed%26) as u8) as char);
        }
        let lib=format!("function regionLibrary($c){{function turn(){{}}function routeTop(){{}}let x;function f(){{}}{global}{head}{padding}'}}{extra}q?a():0;return{{f}}}}");
        let route=if extra=="/*quote*/" {"</a>-->\u{2028}"} else {"a"};
        let mut modules=BTreeMap::from([(route,"export default function(){}".to_owned()),("b","export default function(){}".to_owned())]);
        let sel=BTreeMap::from([(("q".into(),"a".into()),route.into()),(("r".into(),"b".into()),"b".into())]);
        let ArmFacts{f,selectors,routes,..}=arm_facts(&lib,&modules,&sel).unwrap();
        let result=super::data_arms::split(&lib,&mut modules,&sel).unwrap();
        let outputs=if result==lib {vec![]} else {vec![modules[route][27..].to_owned(),modules["b"][27..].to_owned(),result]};
        cases.push(json!(["arms",f.store,f.names,f.modules,f.statements,f.declared,f.uses,f.symbols,f.dispatch,selectors,routes,outputs]));
    }
    std::fs::write(std::env::var("SPLIT_ARMS").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
