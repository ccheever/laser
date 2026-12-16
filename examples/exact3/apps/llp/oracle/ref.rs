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
    corpora();
    page_parts();
    segment_blocks();
    let mut seed = 42u32;
    for (s, q) in [("Zz@[`{", "z"), ("@[`{", "@"), ("AZaz", "az"), ("aaaa", "aa"), ("ab", "abc")] {
        println!("llp_count(s: b\"{}\", q: b\"{}\")=={}", esc(s.as_bytes()), esc(q.as_bytes()), count_ci(s, q));
    }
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
extern crate exact_markdown;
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

fn wire_str(b: &mut Vec<u8>, s: &[u8]) {
    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    b.extend(s);
}

/// Seeded corpora. For each one Rust scan_corpus gives the document order
/// and the reader's index call gives the ranked order for several filters.
fn corpora() {
    let base = std::env::current_dir().unwrap().join("corpora");
    let mut sets: Vec<Vec<(String, String)>> = vec![[
        ("0010-a.md", "# Ten\nbody one"),
        ("0002-b.md", "# Two B\n**Type:** RFC\nzeta"),
        ("2-c.md", "# Two C\n**Status:** Final\n"),
        ("1.10-x.md", "no title 1 here"),
        ("1.9-y.md", "# One Nine\n\nZeta ZETA zeta"),
        ("1-z.md", "# Z\n"),
        ("1.2.3-q.md", "# Deep\nalpha 1.2.3"),
        ("zeta.md", "# Zeta doc\n"),
        ("alpha.md", "Alpha"),
        ("Beta.md", "# beta\nalpha"),
        ("AGENTS.md", "# skip"),
        ("notes.txt", "# skip"),
        ("x.MD", "# skip"),
        ("4294967295-max.md", "# Max\n1"),
        ("10-ten.md", "# Ten again\n10 10"),
        ("9-nine.md", "# Nine\n"),
        ("1.2-two.md", "# One Two\n"),
        ("1.2.3.4-four.md", "# Four"),
    ]
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect()];
    let mut seed = 7u32;
    let mut next = |m: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % m
    };
    for size in [3usize, 7, 31] {
        let mut files = vec![];
        for i in 0..size {
            let parts = next(4);
            let mut name = (0..parts)
                .map(|_| next(13).to_string())
                .collect::<Vec<_>>()
                .join(".");
            name = if name.is_empty() {
                format!("doc{}.md", next(50))
            } else {
                format!("{name}-f{i}.md")
            };
            let words = ["alpha", "Beta", "1", "12", "zeta", "Z"];
            let title = if next(3) == 0 {
                String::new()
            } else {
                format!("# {} {}\n", words[next(6) as usize], next(20))
            };
            let body = format!("{title}{} {}\n", words[next(6) as usize], words[next(6) as usize]);
            if !files.iter().any(|(n, _): &(String, String)| n == &name) {
                files.push((name, body));
            }
        }
        sets.push(files);
    }
    for (k, files) in sets.iter().enumerate() {
        let dir = base.join(format!("c{k}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut given = vec![];
        for (name, body) in files {
            std::fs::write(dir.join(name), body).unwrap();
            wire_str(&mut given, name.as_bytes());
        }
        let entries = scan_corpus(&dir);
        let mut want = vec![];
        let mut rows = vec![];
        for e in &entries {
            wire_str(&mut want, e.path.file_name().unwrap().to_str().unwrap().as_bytes());
            wire_str(&mut rows, e.number.as_bytes());
            wire_str(&mut rows, e.title.as_bytes());
            wire_str(&mut rows, e.body.as_bytes());
        }
        println!("llp_ordercase(files: b\"{}\",expected: b\"{}\")", esc(&given), esc(&want));
        let mut reader = LlpReader::starting_at(dir.display().to_string());
        for q in ["", "1", "10", "1.2.3", "a", "Z", "zeta", "alpha", "Two", " 9 ", "nomatch"] {
            let result = reader
                .call("index", &[Value::str(&dir.display().to_string()), Value::str(q)])
                .unwrap();
            let Value::Record(r) = &result else { panic!() };
            let Value::List(items) = &r[3] else { panic!() };
            let mut order = vec![];
            for item in items.iter() {
                let Value::Record(f) = item else { panic!() };
                // IDs repeat when two names share a number; paths do not.
                let at = entries
                    .iter()
                    .position(|e| Some(e.path.to_string_lossy().as_ref()) == f[3].as_str())
                    .unwrap();
                order.extend(u32::try_from(at).unwrap().to_le_bytes());
            }
            println!(
                "llp_rankcase(rows: b\"{}\",filter: b\"{}\",expected: b\"{}\")",
                esc(&rows),
                esc(q.as_bytes()),
                esc(&order)
            );
        }
    }
}

/// Per-block page rows and link records. Each Rust page is split by block:
/// the block record, its outline entries and its marks, as llp_page_row
/// writes them, and each link record as llp_reference writes it.
fn page_parts() {
    // Relative to the work directory, so no vector names the checkout's
    // or the target directory's absolute path (audit F6).
    let dir = std::path::PathBuf::from("pages");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut long = String::from("# Links Page\n\n**Type:** RFC\n\n");
    for i in 0..12 {
        long += &format!("## Part {i}\n\nPara {i} a [One](0002-target.md) [Plain](plain.md) [Web](https://example.com/{i}) [Anchor](#p{i}) [Gone](nope.md) and A a.\n\n");
    }
    long += "| a | b |\n|---|---|\n| 1 | 2 |\n\n```rs\nlet a = 1;\n```\n";
    for (name, body) in [
        ("0001-links.md", long.as_str()),
        ("0002-target.md", "# Target Doc\n\nSee [back](0001-links.md#part) and [mail](mailto:x@y.z).\n"),
        ("plain.md", "no title here, just a\n"),
    ] {
        std::fs::write(dir.join(name), body).unwrap();
    }
    let mut reader = LlpReader::starting_at(dir.display().to_string());
    let mut entries = scan_corpus(&dir);
    entries.extend(scan_corpus(std::path::Path::new("fixtures")));
    for e in &entries {
        for find in ["", "a", " Target ", "b1"] {
            let page = reader
                .call("page", &[Value::str(&e.path.display().to_string()), Value::str(find)])
                .unwrap();
            let Value::Record(r) = &page else { panic!() };
            let (Value::List(blocks), Value::List(outline), Value::List(marks), Value::List(links)) =
                (&r[7], &r[8], &r[10], &r[11])
            else {
                panic!()
            };
            for (i, block) in blocks.iter().enumerate() {
                let Value::Record(f) = block else { panic!() };
                let id = f[0].as_str().unwrap();
                let mine = |v: &Value| match v {
                    Value::Record(o) => o[0].as_str() == Some(id),
                    other => other.as_str() == Some(id),
                };
                let row = Value::record(vec![
                    block.clone(),
                    Value::list(outline.iter().filter(|v| mine(v)).cloned().collect()),
                    Value::list(marks.iter().filter(|v| mine(v)).cloned().collect()),
                ]);
                let mut b = vec![];
                encode(&row, &mut b);
                println!(
                    "llp_partcase(i: {i},kind: b\"{}\",level: {},label: b\"{}\",body: b\"{}\",find: b\"{}\",expected: b\"{}\")",
                    esc(f[1].as_str().unwrap().as_bytes()),
                    f[2].as_number().unwrap(),
                    esc(f[3].as_str().unwrap().as_bytes()),
                    esc(f[4].as_str().unwrap().as_bytes()),
                    esc(find.as_bytes()),
                    esc(&b)
                );
            }
            if find != "" {
                continue;
            }
            for link in links.iter() {
                let Value::Record(f) = link else { panic!() };
                let index = f[0].as_str().unwrap()[1..].parse::<u32>().unwrap();
                let block = f[4].as_str().unwrap()[1..].parse::<u32>().unwrap();
                let target = f[3].as_str().unwrap();
                let (href, path, number, title) = if f[2] == Value::Bool(true) {
                    match entries.iter().find(|d| d.path.to_string_lossy() == target) {
                        Some(d) => ("", target, d.number.as_str(), d.title.as_str()),
                        None => ("", target, "", f[5].as_str().unwrap()),
                    }
                } else {
                    (target, "", "", "")
                };
                let mut b = vec![];
                encode(link, &mut b);
                println!(
                    "llp_refcase(index: {index},block: {block},text: b\"{}\",href: b\"{}\",path: b\"{}\",number: b\"{}\",title: b\"{}\",expected: b\"{}\")",
                    esc(f[1].as_str().unwrap().as_bytes()),
                    esc(href.as_bytes()),
                    esc(path.as_bytes()),
                    esc(number.as_bytes()),
                    esc(title.as_bytes()),
                    esc(&b)
                );
            }
        }
    }
}

/// Each document is cut by the Rust segmenter into the (tag, label, body)
/// triples the adapter passes to llp_blocks. The answer is the block list of
/// the Rust page for the same document.
fn segment_blocks() {
    use exact_markdown::Segment;
    let dir = std::env::current_dir().unwrap().join("segments");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let docs = [
        "![A cat](cat.png)",
        "![Clip](movie.mp4)",
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        "[Talk](https://youtu.be/abc123)",
        "| a | b |\n|---|---|\n| 1 | **2** |\n| \u{fc}n\u{ef} | x |",
        "| a | b | c |\n|---|---|---|\n| 1 |\n| 1 | 2 | 3 |",
        "| h |\n|---|\n| aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa |",
        "| \u{e9}\u{e9} | x |\n|---|---|\n| y |  |",
        "```exact-chart\n{\"a\":1}\n\n\n```",
        "```widget\nbody\n",
        "```x3wd\n```",
        "intro\n\n![x](y.png)\n\nmid\n\n| h |\n|---|\n| v |\n\nend",
        "# Title\n\n## Sub\n\n###### Six\n\n####### Seven\n\n#NoSpace\n\n#\n\n# \n\n  ### Indented  \n",
        "---\n***\n___\n- - -\n----\n",
        "**Type:** RFC\n**Status:**   Draft  \n**:** empty\n**abcdefghijklmnopqrst:** twenty\n**abcdefghijklmnopqrstu:** long\n**a:**\n**x** y:** z\n",
        "abc:** not meta\n\n**:**a:** v\n\n**a:**b:** w\n",
        "para one\nline two  \n\npara three\n",
        "  ```py\n  x\n  ```\n",
        "text\n```rs\ncode\n\n",
        "```",
        "```\n```",
        "a\n```\n\n\n",
        "a\n\n```\nb",
        "a\r\n```x\r\nb\r\n```\r\nc",
        "a\r\n\r\nb\r\nc\r\n",
        "# H\r\n**Type:** T\r\n---\r\n",
        "x\ry\r\n\r",
        "```\r\na\r\nb\r\n```",
        "x\r\n\r\n```exact-chart\r\n{}\r\n[]\r\n```\r\n",
        "```\r\nb\r\r\n\r\n```",
        "```\nb\r",
        "p\r\nq\r\r\n\r\n",
        "```  rs  \nx\n```",
        "```x\ny\n``` trailing\nafter",
        "```a\n1\n```\n```b\n2\n```",
        "x\u{a0}\n\u{a0}\n\u{3000}y\u{2003}",
        "# \u{a0}T\u{a0}\n",
        "- item\n  ```\n  in list\n  ```\n",
        "para\n\n\n\n",
        "",
        "\n\n",
    ];
    let mut reader = LlpReader::starting_at(dir.display().to_string());
    for (n, doc) in docs.iter().enumerate() {
        let path = dir.join(format!("d{n}.md"));
        std::fs::write(&path, doc).unwrap();
        let mut segs = vec![];
        let mut push = |tag: u8, label: &str, body: &str| {
            segs.push(tag);
            wire_str(&mut segs, label.as_bytes());
            wire_str(&mut segs, body.as_bytes());
        };
        for seg in exact_markdown::segments(doc, 0) {
            match seg {
                Segment::Text(raw) => push(b'T', "", raw),
                Segment::Fence { lang, body, .. } => push(b'F', lang, body),
                Segment::Widget { kind, body, .. } => push(b'W', kind, body),
                Segment::Image { caption, src } => push(b'I', caption, &src),
                Segment::Video { caption, src } => push(b'V', caption, &src),
                Segment::Embed { caption, embed } => push(b'E', caption, &embed.url),
                Segment::Table { rows } => {
                    let mut cells = String::new();
                    for row in rows {
                        for c in row {
                            cells.push_str(&exact_markdown::plain(c));
                            cells.push('\0');
                        }
                        cells.push('\n');
                    }
                    push(b'A', "", &cells)
                }
            }
        }
        let page = reader
            .call("page", &[Value::str(&path.display().to_string())])
            .unwrap();
        let Value::Record(r) = &page else { panic!() };
        let Value::List(blocks) = &r[7] else { panic!() };
        let rows = blocks
            .iter()
            .map(|v| {
                let Value::Record(f) = v else { panic!() };
                Value::record((1..=4).map(|i| f[i].clone()).collect())
            })
            .collect();
        let mut b = vec![];
        encode(&Value::list(rows), &mut b);
        println!("llp_segcase(segs: b\"{}\",expected: b\"{}\")", esc(&segs), esc(&b));
    }
}
