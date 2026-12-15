use closure::{analyse, close_with, Free};
use reference::CONTEXT;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn push(buf: &mut String, rows: &mut Vec<u32>, word: &str) {
    rows.extend([buf.len() as u32, word.len() as u32]);
    buf.push_str(word);
}

fn save(op: &str, buf: &str, rows: &[u32], answer: Result<String, String>, index: &[u32]) {
    let (rc, text) = match answer {
        Ok(v) => (v.len() as i64, v),
        Err(msg) => {
            let code = if msg.contains("needs a function") {
                -9
            } else if msg.contains("declares the context") {
                -10
            } else if msg.contains("destructures") {
                -11
            } else {
                panic!("{msg}")
            };
            (code, msg)
        }
    };
    println!("{}", json!([op, buf, rows, rc, text, index]));
}

fn close(
    session: &str,
    templates: &BTreeMap<String, String>,
    count: usize,
    expected: Option<(BTreeMap<String, String>, String)>,
) {
    let mut store = String::new();
    let mut rows = Vec::new();
    push(&mut store, &mut rows, session);
    for text in templates.values() {
        push(&mut store, &mut rows, text);
    }
    let mut ends = vec![count as u32];
    let result = reference::close_templates(templates, session).map(|(modules, context)| {
        if let Some(pair) = expected {
            assert_eq!(pair, (modules.clone(), context.clone()));
        }
        let mut data = String::new();
        for m in modules.values() {
            data.push_str(m);
            ends.push(data.len() as u32);
        }
        data.push_str(&context);
        data
    });
    save("close", &store, &rows, result, &ends);
}

fn session(s: &str) {
    let result = reference::session_names(s).map(|(b, w)| {
        format!(
            "{}|{}",
            b.into_iter().collect::<Vec<_>>().join(","),
            w.into_iter().collect::<Vec<_>>().join(",")
        )
    });
    save("session", s, &[], result, &[]);
}

fn helpers(s: &str, required: &[&str]) {
    let mut buf = s.to_owned();
    let mut rows = vec![];
    for name in required {
        push(&mut buf, &mut rows, name);
    }
    save(
        "helpers",
        &buf,
        &rows,
        reference::missing_session_helpers(s, required).map(|v| v.join(",")),
        &[s.len() as u32],
    );
}
fn main() {
    for seed in [false, true] {
        let (count, modules, context) = counted(|t, s, a| {
            if seed {
                for text in t.values() {
                    a(text, &BTreeSet::new())?;
                }
            }
            close_with(t, s, a)
        });
        close(
            FIXTURE_SESSION,
            &fixture_templates(),
            count,
            Some((modules, context)),
        );
    }
    for s in [
        "",
        "const f=()=>0",
        "function s(){}",
        r"function s(){let \u006e=0;n++}",
        r"function s(\u{61},p\u0032){a++; p2=3}",
        r"function s(){let n=0;{let \u006e=0;n++}}",
        "function f(){let g=({x})=>x}",
        "function f({a,x:b},[c,d],...rest){const {p,q:r}=a;d++;}",
        "function f(){if(true){var n=1;let other=0}n++;}",
        "function f(){let n; n??=1;let m;m||=2;let p;p&&=3;}",
        "function f(){let n=1;const a=`value=${n++}`}",
        "function f(){let n=1;const a=/[n/]+/gi;}",
        FIXTURE_SESSION,
        "export function s(x,y){let z;z++;x+=y;function f(){y=1}}",
        "function s(){let n=1;{let n=3;n++}const a='é';} function o(){let x=2}",
        "function s(a,b){var c=1;--c; a = b;}",
    ] {
        session(s);
    }
    for (s, list) in [
        ("function s(){}", vec![]),
        (r"function s(){let \u006e=0; n++}", vec![r"()=>({\u006e})", r"()=>n", r"()=>'\u006e'"]),
        (r"function s(a\u0032){}", vec![r"()=>a2", r"()=>a\u{32}"]),
        ("function f(){let n=0;n++}", vec![
            "()=>`v=${n}`",
            "()=>`${n} + ${`${n}`}`",
            "()=>`${({n})}`",
            "()=>/n/.test(n)",
            "()=>n/2",
            "({n})=>n",
            "([n])=>n",
        ]),
        ("function f(n,x,z){let a=1;}", vec!["()=>n??=1", "()=>x<<=z", "()=>a**=2"]),
        ("function f({a,b:c}){}", vec!["()=>[a,c]","()=>{c=1}"]),
        ("const x=1", vec!["()=>x"]),
        ("function s(){let n=0}", vec!["()=>{let $c=2;return $c}"]),
        ("function s(){let n=0}", vec!["()=>{({n}=x)}"]),
        ("function s(){let n=0}", vec![r"()=>{({\u006e}=x)}"]),
        ("function s(){let n=0}", vec![r"()=>{let \u0024c=2}"]),
        (r"function s(\u005A,\u{00005f}){}", vec![r"()=>[Z,_,\u005a]"]),
        (
            "function s(){let n=0;n++}",
            vec!["()=>({n,n2:n})", "n=>n+1", "()=>[n,n,n]"],
        ),
        (
            "function s(a,get,z){let y=0,x=1; x++;}",
            vec!["()=>[a,get,z,x,y]", "()=>++y"],
        ),
        (
            "function f(){let x=1}",
            vec![
                "()=>{let x=2;return x}",
                "()=>42",
                "()=>obj.x",
                "()=>/* x */'x'",
            ],
        ),
        (
            "function s(a,b){let n=0;}",
            vec!["()=>({a,b,n})", "()=>{n+=1;return a}", "b=>[a,b]"],
        ),
    ] {
        let t = list
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.to_string()))
            .collect();
        close(s, &t, list.len(), None);
    }
    helpers(
        "export default $c=>{return controlEditor(1)+kept('k',[],()=>2);}",
        &["kept", "controlEditor", "controlPublish"],
    );
    helpers(
        "const n=1;function f(k){return [n,k,m,m]}",
        &["m", "m", "k", "n"],
    );
    helpers("()=>[obj.x, 'x',/*x*/'é']", &["x"]);
    helpers("({x:y})=>[y,z]", &["y", "z"]);
    helpers("()=>/[a-z]/g.test(x)", &["a","z","g","x"]);
    helpers("()=>`${x} ${y}`", &["x","y"]);
    helpers(r"()=>[\u007a,a\u0032]", &["a2","z"]);
    helpers("x=>[x,y,z]", &["z", "y", "x"]);
    for i in 0..15 {
        let s = format!("function s(a{i}){{let b{i}=0,k{i}=2;}}");
        let bodies = [
            format!("()=>[a{i},b{i},k{i}]"),
            format!("()=>{{b{i}=k{i};return {{b{i}}}}}"),
        ];
        close(
            &s,
            &BTreeMap::from([
                ("a".into(), bodies[0].clone()),
                ("b".into(), bodies[1].clone()),
            ]),
            2,
            None,
        );
    }
}
