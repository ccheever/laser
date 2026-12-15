#[test]
fn web_split_examples() {
    use serde_json::json;
    use super::data_split;
    let mut cases=vec![];
    for rows in [vec![],vec![("notes","regions/a.js")],vec![("item","regions/b.js"),("α\"","regions/c.js")]] {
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
