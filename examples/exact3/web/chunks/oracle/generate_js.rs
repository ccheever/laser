use chunks::*;
use reference::CONTEXT;
use std::collections::BTreeMap;

fn main() {
    let mut dst = [0; 512];
    let mut seed = 0x9ca7eb81_u32;
    let mut done = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = format!("x{i}");
        let stmt =
            ["", "a++", "--z", "a+=z", "a=z", "z=z+1", "a==z", "/*a*/a++"][(seed >> 29) as usize];
        let binding = if i % 3 == 0 { r"\u007a" } else { "z" };
        let session = format!("function s(a){{let {binding}=1,{x}=a;{stmt}}}");
        let (bound, written) = closure::session_names(&session).unwrap();
        let names = format!(
            "{}|{}",
            bound.into_iter().collect::<Vec<_>>().join(","),
            written.into_iter().collect::<Vec<_>>().join(",")
        );
        let n = web_session_names(session.as_bytes(), &mut dst).unwrap();
        assert!(chunks::took("web_session_names"), "skipped K on case {i}");
        assert_eq!(n, names.len() as i64, "{session}");
        assert_eq!(&dst[..n as usize], names.as_bytes(), "{session}");
        let body = [
            "()=>a++",
            "()=>z",
            "()=>({a,z})",
            "a=>[a,z]",
            "()=>{z+=a;return a}",
            "()=>obj.a",
            "()=>{let z=2;return z}",
            "()=>[a,a,z]",
            "()=>{let $c=2}",
            "()=>{({a}=obj)}",
            "()=>({a:z})",
            "()=>'z\\'a'",
            "()=>a===z",
            "()=>{return ++a}",
            "()=>/*a*/z",
            "()=>[a,\n z]",
            "()=>`value=${z}`",
            "()=>`${`${a}`} ${z}`",
            "({a})=>[a,z]",
            "([z])=>[a,z]",
            "()=>a??=z",
            "()=>z**=2",
            "()=>a&&=z",
            "()=>z||=a",
            "()=>a<<=1",
            "()=>/a[az]/g.test(z)",
            "()=>a/z",
            "()=>{if(a){var z=1}return z}",
            "()=>{let {a}=obj;return [a,z]}",
            "()=>{let [z]=obj;return [z,a]}",
            "()=>`${({a})}`",
            "({x:a})=>[a,z]",
        ][(seed as usize >> 20) & 31];
        let first = if i % 5 == 0 { r"\u{61}" } else { "a" };
        let other = format!("()=>[{first},z,{x}]");
        let mut store = format!("{session}{body}{other}");
        let templates = BTreeMap::from([
            ("a".to_owned(), body.to_owned()),
            ("b".to_owned(), other.clone()),
        ]);
        let result = closure::close_templates(&templates, &session);
        let a = session.len() as u32;
        let b = body.len() as u32;
        let mut ends = [0; 3];
        let rc = web_close_templates(
            store.as_bytes(),
            &[0, a, a, b, a + b, other.len() as u32],
            &mut dst,
            &mut ends,
        )
        .unwrap();
        assert!(chunks::took("web_close_templates"), "skipped K on case {i}");
        match result {
            Ok((modules, ctx)) => {
                let expected = format!("{}{}{ctx}", modules["a"], modules["b"]);
                assert_eq!(rc, expected.len() as i64, "{store} {expected}");
                assert_eq!(&dst[..rc as usize], expected.as_bytes(), "{store}");
                assert_eq!(
                    ends,
                    [
                        2,
                        modules["a"].len() as u32,
                        (modules["a"].len() + modules["b"].len()) as u32
                    ],
                    "{store}"
                );
            }
            Err(msg) => {
                let name = if rc == -11 {
                    &store.as_bytes()[ends[0] as usize..][..ends[1] as usize]
                } else {
                    &[]
                };
                let n = web_chunks_closure_message(rc, name, &mut dst).unwrap();
                assert_eq!(n, msg.len() as i64, "{store} {msg}");
                assert_eq!(&dst[..n as usize], msg.as_bytes(), "{store}");
            }
        }
        let helper = format!("{body};{x}({first})");
        let b = helper.len() as u32;
        let missing = closure::missing_session_helpers(&helper, &["z", "a", "obj", "a"])
            .unwrap()
            .join(",");
        store.clear();
        store.push_str(&helper);
        store.push_str("zaobja");
        let rc = web_missing_session_helpers(
            store.as_bytes(),
            b,
            &[b, 1, b + 1, 1, b + 2, 3, b + 5, 1],
            &mut dst,
        )
        .unwrap();
        assert!(
            chunks::took("web_missing_session_helpers"),
            "skipped K on case {i}"
        );
        assert_eq!(rc, missing.len() as i64, "{body} {missing}");
        assert_eq!(&dst[..rc as usize], missing.as_bytes(), "{body}");
        // A separate general-module corpus exercises the bridge on valid
        // syntax outside the fragment and on Oxc diagnostics.
        let module = match i % 8 {
            0 => format!("function f({x}){{let π=0,a;function h(){{a++}}}}"),
            1 => format!("class A {{ *f({x}){{let π,z;yield π++}} }}"),
            2 => format!("const {x}=()=>0"),
            3 => format!("function f({x}){{"),
            4 => format!("function s({{a: π}},[z]){{let {x}=1}}"),
            _ => session.clone(),
        };
        let candidate = match (seed >> 12) & 7 {
            0 => "async()=>{await foo(π); return {π,z}}",
            1 => "()=>{({π}=obj)}",
            2 => "()=>{let $c=2;return π}",
            3 => "()=>{",
            4 => r"()=>({\u03c0,z,a})",
            5 => "()=>{class C{#x=π}return C}",
            _ => body,
        };
        let batch = BTreeMap::from([
            ("a".to_string(), candidate.to_string()),
            ("β".to_string(), format!("()=>[π++,z,{x}]")),
        ]);
        assert_eq!(
            adapted::session_names(&module),
            reference::session_names(&module),
            "session {i}"
        );
        assert!(chunks::took("web_chunks_resolve"));
        assert_eq!(
            adapted::close_templates(&batch, &module),
            reference::close_templates(&batch, &module),
            "templates {i}"
        );
        assert!(chunks::took("web_chunks_resolve"));
        let required = ["z", "π", "a", "obj", "π", x.as_str()];
        let query = format!("{candidate};{x}()");
        assert_eq!(
            adapted::missing_session_helpers(&query, &required),
            reference::missing_session_helpers(&query, &required),
            "helpers {i}"
        );
        assert!(chunks::took("web_chunks_resolve"));
        // A separate standalone comparison. Vary both label positions,
        // nested blocks, quoted delimiters and non-ASCII byte counts.
        let tail = match (seed >> 8) % 6 {
            0 => "",
            1 => "  \n",
            2 => "if (true) {",
            3 => "let value='🙂}'; ",
            4 => "if (false) { }",
            _ => "/* { */ if (true) { let value = 0;\n",
        };
        let open = format!("function f({x}){{{tail}");
        let expected = reference::session_names(&open).unwrap_err();
        let size = web_chunks_block_error(open.as_bytes(), &mut dst).unwrap();
        assert!(chunks::took("web_chunks_block_error"));
        assert_eq!(size, expected.len() as i64, "{open} {expected}");
        assert_eq!(&dst[..size as usize], expected.as_bytes(), "{open}");
        done += 1;
    }
    println!("{done}");
}
