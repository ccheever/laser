use super::*;
use exact_plan::Plan;
use serde_json::{json, Value as Json};
use values::*;

include!(concat!(env!("TMPDIR"), "/dag.rs"));

fn body(plan: &Plan, name: &str, args: &[Value]) {
    let row = plan.fetch_named(name).unwrap();
    let q = fetches::declared_request(plan, name, args, |_| None).unwrap();
    let (spec, canonical) = request_rows(plan, row, args);
    let mut got = vec![0];
    got.extend(&q.body);
    println!(
        "seam_test_declared(spec: {},values: {},document: {},graphql: {},want: {})",
        lit(spec),
        lit(canonical),
        lit(plan.str(row.document)),
        plan.str(row.body) == "graphql",
        lit(got)
    );
    bytes(
        format!(
            "seam_fetches_scope(origin: {},edit dst: buf.as_mut_slice())",
            lit(plan.str(row.origin))
        ),
        q.grants.as_ref().unwrap().as_bytes(),
    );
    let ty = plan.sources[row.source.0 as usize].name;
    let source = plan.str(ty);
    for status in [199, 300, 401, 503] {
        let reply = Outcome::Response(Response {
            status,
            body: vec![],
            headers: vec![],
        });
        let Err(DataError::Failed(code, message, _)) =
            fetches::decode_source_reply(plan, exact_plan::TypesId(0), source, reply)
        else {
            panic!()
        };
        println!("seam_fetches_reply(source: {},origin: {},message: b\"\",kind: 0,status: {status},edit dst: buf.as_mut_slice())=={} and gr_eq(a: buf.as_slice().take({}),b: {})",lit(source),lit(plan.str(row.origin)),((code as u64+1)<<32)+message.len() as u64,message.len(),lit(message));
    }
}

fn json_case(v: Json, repeat: bool) {
    let mut b = vec![];
    tape(&mut b, &v);
    let mut out = String::new();
    fetch_template::request_json(&v, &mut out);
    fn count(v: &Json) -> usize {
        1 + match v {
            Json::Array(a) => a.iter().map(count).sum::<usize>(),
            Json::Object(a) => a.values().map(count).sum::<usize>(),
            _ => 0,
        }
    }
    let visits = count(&v) * (1 + repeat as usize);
    println!(
        "seam_test_json(tape: {},mode: 0,repeat: {repeat},visits: {visits},want: {})",
        lit(b),
        lit(out)
    );
}
pub fn harvest() {
    dag();
    let mut builder=exact_plan::builder::PlanBuilder::new(0,0);
    let number=builder.primitive(exact_plan::TypeKind::Number);
    let src=builder.source("query",&[number],number);
    builder.fetch(src,"POST","https://api.example.test/q","https://api.example.test",
                  &["id"],&[("Accept","text/plain")],"graphql","query { id }","");
    let plan=builder.finish().unwrap();
    body(&plan,"query",&[Value::Number(1.5)]);
    for n in [8, 64] {
        for repeat in [false, true] {
            json_case(json!({"alpha":24.0,"items":vec![24.5;n]}), repeat)
        }
    }
    json_case(
        json!({"a":["\u{8}\u{c}a\"\\é",true,false,null,0.0,-0.0,1e-7,1e21,0.000001],"z":{}}),
        false,
    );
    for v in [
        Value::Unit,
        Value::Option(None),
        Value::Number(-0.),
        Value::Number(1.25),
        Value::Number(f64::INFINITY),
        Value::some(Value::str("long string\nquote\"")),
        Value::record(vec![
            Value::Bool(true),
            Value::list(vec![Value::Number(3.), Value::str("")]),
        ]),
    ] {
        let mut b = vec![];
        wire_value(&mut b, &v, false);
        for mode in [1, 2] {
            let mut out = String::new();
            if mode == 1 {
                encoding::value_json(&v, &mut out)
            } else {
                encoding::untyped_json(&v, &mut out);
                let mut wire = vec![];
                plan_value(&mut wire, &v);
                println!("seam_test_untyped(data: {},want: {})", lit(wire), lit(&out))
            }
            println!(
                "seam_test_json(tape: {},mode: {mode},repeat: false,visits: 0,want: {})",
                lit(&b),
                lit(out)
            );
        }
    }
    for text in ["Palo Alto & 1/2", "a-b.c_d~e", "é", ";?#{}%", ""] {
        bytes(
            format!(
                "seam_fetch_template_encode(text: {},edit dst: buf.as_mut_slice())",
                lit(text)
            ),
            fetch_template::encode(text).as_bytes(),
        )
    }
    let names = ["q", "n", "b"];
    let args = [Value::str("a b"), Value::Number(52.5), Value::Bool(true)];
    for text in [
        "https://x.test/s?q={q}&n={n}&b={b}",
        "Bearer {secret:t}",
        "{x}",
        "bad{",
        "{n}{n}",
        "literal",
    ] {
        let result = fetch_template::expand(text, |p| match p {
            fetch_template::Part::Param(n) => {
                fetch_template::argument(&names, &args, n).map(|t| fetch_template::encode(&t))
            }
            fetch_template::Part::Secret(_) => None,
        });
        println!(
            "seam_test_expand(s: {},ok: {},want: {})",
            lit(text),
            result.is_some(),
            lit(result.unwrap_or_default())
        );
    }
    for (target, prefix) in [
        ("https://host/secret", "https://host/"),
        ("https://secret/foo", "https://"),
        ("https://host/", "http:"),
        ("!", ""),
    ] {
        let mut calls = std::cell::RefCell::new(vec![]);
        let refused = request::secret_in_origin(target, prefix, |s| {
            calls.borrow_mut().push(s.to_owned());
            auth::Url::parse(s)?.origin()
        });
        let calls = calls.get_mut();
        let marked = calls.get(1).cloned().unwrap_or_default();
        println!(
            "seam_test_marker(target: {},prefix: {},marked: {},calls: {},refused: {refused})",
            lit(target),
            lit(prefix),
            lit(marked),
            calls.len()
        );
    }
}

pub fn project() {
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let ty = b.primitive(exact_plan::TypeKind::Number);
    let id = b.source("getN", &[], ty);
    b.fetch(
        id,
        "GET",
        "https://api.test/n",
        "https://api.test",
        &[],
        &[],
        "",
        "",
        "",
    );
    let plan = b.finish().unwrap();
    let row = plan.fetch_named("getN").unwrap();
    let spec = projection(&plan, row, ty);
    for raw in ["42", "1.25", "null", "false", "[]", "{}", "\"no\"", "!"] {
        let reply = Outcome::Response(Response {
            status: 200,
            body: raw.as_bytes().to_vec(),
            headers: vec![],
        });
        let mut want = vec![];
        match fetches::decode_reply_of(&plan, row, ty, "getN", reply) {
            Ok(value) => {
                want.push(0);
                wire_value(&mut want, &value, true)
            }
            Err(DataError::Failed(code, s, why)) => {
                if code == failure::FailureCode::Shape {
                    want.push(1)
                } else {
                    want.push(2);
                    blob(&mut want, &why)
                }
                want.extend(s.as_bytes())
            }
            _ => panic!(),
        }
        println!(
            "seam_test_projection(spec: {},body: {},want: {})",
            lit(&spec),
            lit(raw),
            lit(want)
        );
    }
    let raw = r#"{"a":{"b/c":[1,{"~d":2}]},"":3}"#;
    let j = serde_json::from_str(raw).unwrap();
    for p in [
        "",
        "/a/b~1c/0",
        "/a/b~1c/1/~0d",
        "/",
        "/a/b~1c/01",
        "/a/missing",
    ] {
        let got = fetch_template::pointer(&j, p);
        println!(
            "seam_test_pointer(raw: {},path: {},graphql: false,ok: {},want: {})",
            lit(tree(&j,&mut vec![])),
            lit(p),
            got.is_some(),
            lit(got.map(|v| v.to_string()).unwrap_or_default())
        );
    }
    for raw in [
        r#"{"data":null,"errors":[{"message":"no repo","extensions":{"code":"NOT_FOUND"}},{"message":"x"}]}"#,
        r#"{"data":1}"#,
        r#"{"errors":[]}"#,
    ] {
        let got = fetch_template::graphql_error(&serde_json::from_str(raw).unwrap());
        let mut want = vec![];
        if let Some((m, c)) = &got {
            blob(&mut want, m);
            want.extend(c.as_bytes())
        }
        println!(
            "seam_test_pointer(raw: {},path: b\"\",graphql: true,ok: {},want: {})",
            lit(tree(&serde_json::from_str(raw).unwrap(),&mut vec![])),
            got.is_some(),
            lit(want)
        )
    }
}

pub fn preload() {
    use request::{Preload, PreloadFillError, PreloadPart::*, PreloadWhen};
    let launch=request::Launch::new("fixture",|_|{});
    let named=request::LaunchRequest::new(launch.name,Request::get("https://x.test/"));
    println!("seam_test_preload_launch(name: {},when: {})",lit(named.name),named.when as u32);
    for missing in [false,true] {
        let parts=if missing {
            &[Literal("https://x.test/"),Secret("k"),Env("invalid","-"),Secret("miss")][..]
        } else {
            &[Literal("https://x.test/"),Secret("k"),Env("invalid","-"),Secret("ke")][..]
        };
        let manifest=Preload{name:"p",method:"PATCH",url:parts,headers:&[("h",&[Literal("https://x.test/"),Secret("k"),Env("invalid","-"),Secret("ke")])],body:Some(parts),timeout_ms:Some(0),when:PreloadWhen::Foreground,secrets:&["k","ke","k"]};
        let mut replies=["0","YZ","x"].into_iter();
        let mut parsed=vec![];
        let seen=std::cell::RefCell::new(Vec::<String>::new());
        let r=manifest.fill(|_| replies.next().map(String::from),|s|{seen.borrow_mut().push(s.to_owned());auth::Url::parse(s)?.origin()});
        parsed.extend(seen.into_inner());
        let first=parsed[2].find("exactpreloadsecret").unwrap()+1;
        println!("seam_test_parts(safe: true,found: false,missing: {missing},expected: {},first: {first},status: 0)",lit(&parsed[0]));
        match r {
            Ok(q)=>{
                assert_eq!(q.method,"PATCH");
                assert_eq!(q.timeout_ms,Some(0));
                assert_eq!(q.headers,[("h".to_owned(),q.url.clone())]);
                assert_eq!(q.body,q.url.as_bytes());
                println!("seam_test_parts(safe: false,found: false,missing: false,expected: {},first: 0,status: 0)",lit(q.url));
                for (i,tag) in [1,2,3,0].into_iter().enumerate(){
                    println!("seam_request_preload_field(i: {i},headers: {},body: {})=={tag}",q.headers.len(),!q.body.is_empty());
                }
            }
            Err(PreloadFillError::MissingSecret("miss"))=>println!("seam_test_parts(safe: false,found: false,missing: true,expected: {},first: 0,status: 5)",lit("")),
            _=>unreachable!()
        }
    }
    const SAFE: &[request::PreloadPart] = &[Literal("https://x.test/"), Secret("key")];
    const BAD: &[request::PreloadPart] = &[Literal("https://"), Secret("key"), Literal("/x")];
    const PLAIN: &[request::PreloadPart] = &[Literal("https://x.test/p")];
    const INVALID: &[request::PreloadPart] = &[Literal("bad")];
    for (index, url) in [SAFE, BAD, PLAIN, INVALID].into_iter().enumerate() {
        for missing in [false, true] {
            let request = Preload {
                name: "p",
                method: "GET",
                url,
                headers: &[("x", &[Secret("key")])],
                body: None,
                timeout_ms: None,
                when: PreloadWhen::Start,
                secrets: &["key"],
            };
            let trace = std::cell::RefCell::new(vec![]);
            let r = request.fill(
                |_| {
                    trace.borrow_mut().push(3);
                    (!missing).then(|| "x".into())
                },
                |s| {
                    trace.borrow_mut().push(1);
                    auth::Url::parse(s)?.origin()
                },
            );
            let terminal = match r {
                Ok(_) => 0,
                Err(PreloadFillError::InvalidUrl) => 4,
                Err(PreloadFillError::MissingSecret(_)) => 5,
            };
            println!("seam_test_preload(index: {index},missing: {missing},trace: {},terminal: {terminal})",lit(trace.into_inner()))
        }
    }
}

pub fn deep() {
    for n in [126,127,128,129,140,200,512] {
        for object in [false,true] {
            let mut v=if object {Json::from("leaf")} else {Json::from(42)};
            for _ in 0..n {
                v=if object {Json::Object([("a".into(),v)].into_iter().collect())} else {Json::Array(vec![v])};
            }
            let p=if object {"/a"} else {"/0"}.repeat(n);
            let got=fetch_template::pointer(&v,&p);
            println!("seam_test_pointer(raw: {},path: {},graphql: false,ok: {},want: {})",lit(tree(&v,&mut vec![])),lit(p),got.is_some(),lit(got.map(|x|x.to_string()).unwrap_or_default()));
            let mut j=serde_json::json!({"errors":[{"message":"boom","extensions":{"code":if object {"E_DEEP"} else {"E"}}}]});
            j["extra"]=v;
            let got=fetch_template::graphql_error(&j);
            let mut want=vec![];
            if let Some((m,c))=&got {blob(&mut want,m);want.extend(c.as_bytes());}
            println!("seam_test_pointer(raw: {},path: b\"\",graphql: true,ok: {},want: {})",lit(tree(&j,&mut vec![])),got.is_some(),lit(want));
        }
    }
}
