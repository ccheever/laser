fn main() {
    let root = std::path::Path::new("root-test");
    std::fs::create_dir_all(root.join("llp")).unwrap();
    assert_eq!(
        llp_terminal::corpus::discover_default_root(&root.join("deep")),
        root.join("llp")
    );
    let mut reader = LlpReader::starting_at("/books");
    for src in ["start", "typo", ""] {
        let mut b = vec![];
        let v = reader.call(src, &[]).unwrap_or_else(|e| Value::str(&e));
        encode(&v, &mut b);
        println!("llp_startcase(src: b\"{src}\",expected: b\"{}\")", esc(&b));
    }
    fixtures();
    catalog();
    edges();
    let mut seed = 42u32;
    let mut inputs = vec!["", "X", "1211", "CoreEngine", "AaAa", "aAaa", "aa"]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    for n in 1..10 {
        inputs.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (97 + ((seed >> 16) % 4) as u8) as char
                })
                .collect(),
        );
    }
    for s in &inputs {
        let result = llp_terminal::corpus::count_ci(s, "a");
        let bytes = s
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("llp_count(s: b\"{}\", q: b\"a\")=={}", bytes, result);
    }
}
use exact_plan::Value;
use exact_terminal::CallHandler;
use llp_terminal::{corpus::*, LlpReader};
include!("adapter/wire.rs");
fn esc(s: &[u8]) -> String {
    s.iter().map(|x| format!("\\x{x:02x}")).collect()
}
fn fixtures() {
    let dir = std::env::current_dir().unwrap().join("fixtures");
    std::fs::create_dir_all(&dir).unwrap();
    for name in [
        "1172.005-slug.rfc.md",
        "1211-terminal.md",
        "4294967295-test.md",
        "4294967296-x.md",
        "-x.md",
        "0000-root.md",
        "1..2-gap.md",
        "1.-a",
        "10",
        "AB",
        "",
        "12.0.4-b",
    ] {
        let (number, key) = parse_llp_number(name);
        let hash = key
            .iter()
            .fold(0u32, |h, x| h.wrapping_mul(31).wrapping_add(*x));
        println!(
            "llp_numcase(s: b\"{}\", len: {}, count: {}, hash: {hash})",
            esc(name.as_bytes()),
            number.len(),
            key.len()
        );
    }
    let mut reader = LlpReader::starting_at(dir.display().to_string());
    for (name, body) in [
        (
            "0000-root.md",
            "# Home\n\n**Type:** RFC\n**Status:** Draft\n\nHello CoreEngine\n\n---\n\n## Intro",
        ),
        (
            "1211-reader.md",
            "# LLP 1211\n\nSome text\nnext\n\n```rs\nlet a = 1;\n```",
        ),
        ("12.42-section.md", " **Type:** Spec \n# Hello\n\nBody"),
        ("unmarked.md", "plain text"),
        ("AGENTS.md", "skip"),
        ("a.MD", "skip"),
        ("name.md.md", "# Title\n# Second\n**Status:** open"),
        (".md", ""),
    ] {
        std::fs::write(dir.join(name), body).unwrap()
    }
    std::fs::create_dir_all("io").unwrap();
    std::fs::write("io/invalid.md", [255]).unwrap();
    let bad = scan_corpus(std::path::Path::new("io"));
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].body, "");
    for e in scan_corpus(&dir) {
        let mut b = vec![];
        encode(
            &Value::record(vec![
                Value::str(&e.id),
                Value::str(&e.number),
                Value::Number(e.sort_key.len() as f64),
                Value::Number(e.depth as f64),
                Value::str(&e.title),
                Value::str(&e.title_lower),
                Value::str(&e.kind),
                Value::str(&e.status),
                Value::str(&e.body_lower),
            ]),
            &mut b,
        );
        println!(
            "llp_entrycase(name: b\"{}\", s: b\"{}\", expected: b\"{}\")",
            e.path.file_name().unwrap().to_str().unwrap(),
            esc(e.body.as_bytes()),
            esc(&b)
        );
        let Value::Record(page) = reader
            .call(
                "page",
                &[
                    Value::str(&e.path.display().to_string()),
                    Value::str("CoreEngine"),
                ],
            )
            .unwrap()
        else {
            panic!()
        };
        let Value::List(blocks) = &page[7] else {
            panic!()
        };
        let mut rows = vec![];
        for v in blocks.iter() {
            let Value::Record(f) = v else { panic!() };
            rows.push(Value::record((1..=4).map(|i| f[i].clone()).collect()));
        }
        b.clear();
        encode(&Value::list(rows), &mut b);
        println!(
            "llp_blockcase(s: b\"{}\", expected: b\"{}\")",
            esc(e.body.as_bytes()),
            esc(&b)
        );
    }
    for q in ["1211", "CoreEngine", "a", "aa", ""] {
        let c = count_ci("1211 CoreEngine coreengine aaaa", q);
        println!("llp_count(s: b\"1211 CoreEngine coreengine aaaa\", q: b\"{q}\")=={c}")
    }
}
fn catalog() {
    let dir = std::path::Path::new("fixtures");
    let entries = scan_corpus(dir);
    let mut reader = LlpReader::starting_at("fixtures");
    for q in [
        "",
        " 1211 ",
        "CoreEngine",
        "Home",
        "Hello",
        "sec",
        "no-such-index",
        "0",
    ] {
        let result = reader
            .call("index", &[Value::str("fixtures"), Value::str(q)])
            .unwrap();
        let Value::Record(r) = &result else { panic!() };
        let Value::List(items) = &r[3] else { panic!() };
        let mut cols = vec![];
        for item in items.iter() {
            let Value::Record(f) = item else { panic!() };
            let e = entries
                .iter()
                .find(|e| Some(e.id.as_str()) == f[0].as_str())
                .unwrap();
            let mut b = vec![];
            encode(item, &mut b);
            cols.extend(b.clone());
            println!("llp_rowcase(id: b\"{}\",number: b\"{}\",title: b\"{}\",path: b\"{}\",kind: b\"{}\",status: b\"{}\",depth: {},current: {},body: b\"{}\",filter: b\"{}\",expected: b\"{}\")",e.id,e.number,e.title,e.path.display(),e.kind,e.status,e.depth,e.path==entries[0].path,esc(e.body.as_bytes()),q,esc(&b));
        }
        let mut b = vec![];
        encode(&result, &mut b);
        println!(
            "llp_indexcase(rows: b\"{}\",total: {},shown: {},expected: b\"{}\")",
            esc(&cols),
            entries.len(),
            items.len(),
            esc(&b)
        );
    }
    for (i, e) in entries.iter().enumerate() {
        let res = reader
            .call(
                "page",
                &[Value::str(&e.path.display().to_string()), Value::str("a")],
            )
            .unwrap();
        let Value::Record(r) = &res else { panic!() };
        let mut all = vec![];
        encode(&res, &mut all);
        let part = |j: usize| {
            let mut b = vec![];
            encode(&r[j], &mut b);
            esc(&b)
        };
        let prev = if i == 0 {
            u32::MAX
        } else {
            u32::try_from(i).unwrap() - 1
        };
        let next = if i + 1 == entries.len() {
            u32::MAX
        } else {
            u32::try_from(i).unwrap() + 1
        };
        assert_eq!(
            r[12].as_str().unwrap(),
            entries
                .get(prev as usize)
                .map(|e| e.path.display().to_string())
                .unwrap_or_default()
        );
        assert_eq!(
            r[13].as_str().unwrap(),
            entries
                .get(next as usize)
                .map(|e| e.path.display().to_string())
                .unwrap_or_default()
        );
        println!(
            "llp_neighbors(i: {i},count: {})==0x{prev:08x}{next:08x}",
            entries.len()
        );
        println!("llp_pagecase(path: b\"{}\",number: b\"{}\",title: b\"{}\",kind: b\"{}\",status: b\"{}\",blocks: b\"{}\",outline: b\"{}\",marks: b\"{}\",links: b\"{}\",prev: b\"{}\",next: b\"{}\",hits: {},expected: b\"{}\")",e.path.display(),e.number,e.title,e.kind,e.status,part(7),part(8),part(10),part(11),r[12].as_str().unwrap(),r[13].as_str().unwrap(),r[9].as_number().unwrap(),esc(&all));
    }
}
fn edges() {
    let mut reader = LlpReader::starting_at("empty");
    std::fs::create_dir_all("empty").unwrap();
    std::fs::create_dir_all("edge").unwrap();
    std::fs::write("edge/bad.md", [255]).unwrap();
    for (path, missing) in [("empty", true), ("edge/bad.md", false)] {
        let mut b = vec![];
        encode(&reader.call("page", &[Value::str(path)]).unwrap(), &mut b);
        println!(
            "llp_errorcase(path: b\"{path}\",missing: {missing},expected: b\"{}\")",
            esc(&b)
        );
    }
    std::fs::create_dir_all("many").unwrap();
    for i in 0..121 {
        std::fs::write(format!("many/{i}-item.md"), "# Title").unwrap();
    }
    let Value::Record(idx) = reader.call("index", &[Value::str("many")]).unwrap() else {
        panic!()
    };
    println!("llp_limit(expected: {})", idx[2].as_number().unwrap());
    std::fs::create_dir_all("tables").unwrap();
    std::fs::write(
        "tables/1-test.md",
        "| A | B |\n| --- | --- |\n| long | 2 |\n",
    )
    .unwrap();
    let Value::Record(page) = reader
        .call("page", &[Value::str("tables/1-test.md")])
        .unwrap()
    else {
        panic!()
    };
    let Value::List(items) = &page[7] else {
        panic!()
    };
    let Value::Record(row) = &items[0] else {
        panic!()
    };
    let mut b = vec![];
    encode(
        &Value::list(vec![Value::record(
            (1..=4).map(|i| row[i].clone()).collect(),
        )]),
        &mut b,
    );
    println!("llp_tablecase(expected: b\"{}\")", esc(&b));
}
