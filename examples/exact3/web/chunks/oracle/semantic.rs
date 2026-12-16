use serde_json::json;
use std::collections::BTreeMap;

fn save(op: u32, input: Free, result: Result<String, String>, ends: Vec<usize>) {
    let (rc, text) = match result {
        Ok(v) => (v.len() as i64, v),
        Err(e) => (-4 - e.len() as i64, e),
    };
    println!(
        "{}",
        json!([
            op,
            String::from_utf8(input.store).unwrap(),
            input.rows.as_flattened(),
            rc,
            text,
            ends
        ])
    );
}

pub fn run() {
    for s in [
        "function f(){}",
        "export const f=()=>0",
        "function f(){",
        "function f(){let x; function h(){x=3;let z}} function g(){let y}",
        "class A { async *m({x:y},...z){yield y++;} }",
        "function f(){let 文字,π=0;π++}",
        "function s(){let a=1; {let b;a+=b} return a}",
        "function f({a: x},[y]){y=x}",
        "let = ; let @",
        "const a='",
        "let x=01; let a=02;",
        "const x=😀",
        "let \u{200b}",
        "function s(){let a; a=1; a;}",
        "function s(){let a; function f(){let a;a=3}}",
    ] {
        let mut input = Free::default();
        input.module(s);
        let result = reference::session_names(s).map(|(bound, written)| {
            format!(
                "{}|{}",
                bound.into_iter().collect::<Vec<_>>().join(","),
                written.into_iter().collect::<Vec<_>>().join(",")
            )
        });
        save(0, input, result, vec![]);
    }
    for (s, names) in [
        (
            "export default ()=>π+x+foo(x)",
            &["π", "x", "foo", "x", "bar"][..],
        ),
        ("class A {#x; m(){return a}}", &["A", "a", "x"]),
        ("const a=1; b(a)", &[]),
        ("", &["a"]),
        ("let $c=1;({x}=obj)", &["$c", "x"]),
        ("({x}=", &["x"]),
        (r"\u0061+z", &["a", "z", "a", ""]),
    ] {
        let mut input = Free::default();
        input.module(s);
        input.helpers(names);
        save(
            2,
            input,
            reference::missing_session_helpers(s, names).map(|v| v.join(",")),
            vec![],
        );
    }
    let s = "function s(a){let π=1,z=2,get=3,getz=4;z++}";
    for (session, bodies) in [
        (s, &[][..]),
        (s, &[""]),
        (s, &["()=>[a,π]", "()=>({π,a,z,get,getz})", "()=>π++"]),
        (s, &[r"()=>({\u03c0,z,a})", "()=>π++"]),
        (s, &["()=>({get,getz,a,z})", "()=>{let a=1; return a}"]),
        (s, &["()=>({a:π})", "()=>({π})", "()=>π=2"]),
        (s, &["()=>{({π}=obj)}"]),
        (s, &["()=>{({other}=obj)}"]),
        (s, &["()=>{let $c; ({π}=obj)}", "function f(){"]),
        (s, &["()=>π++", "()=>{let $c}"]),
        (s, &["function f(){"]),
        ("function f(){", &["()=>{let $c}"]),
        ("()=>0", &["("]),
        (s, &["async()=>{for(const a of xs){await f(a)}return π}"]),
        (s, &["()=>{class A{#z=z;f(){return π}}return new A()}"]),
        (s, &["()=>[π,z,a,π,z,a]", "()=>[a++,π++]"]),
        ("function f(){let a,b,c;}", &["()=>({a,b,c})", "()=>c++"]),
    ] {
        let mut input = Free::default();
        input.module(session);
        let templates: BTreeMap<_, _> = bodies
            .iter()
            .enumerate()
            .map(|(i, &t)| (i.to_string(), t.to_owned()))
            .collect();
        for t in templates.values() {
            input.module(t);
        }
        let mut ends = vec![templates.len()];
        let result = reference::close_templates(&templates, session).map(|(modules, ctx)| {
            let mut out = String::new();
            for text in modules.values() {
                out.push_str(text);
                ends.push(out.len());
            }
            out + &ctx
        });
        save(1, input, result, ends);
    }
}
