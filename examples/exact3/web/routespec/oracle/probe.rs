#[test]
fn routespec_boundaries() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    let mut seed = 1212u32;
    let mut bodies = vec![
        vec![],
        vec![255],
        vec![33],
        vec![33, 255],
        vec![33, 19],
        vec![33, 61],
        vec![33, 16, 12, 5, 0],
        vec![33, 16, 30, 12, 0, 0, 0, 33, 16, 29, 13, 0, 0, 0, 12, 2, 0],
        vec![31, 8, 0, 0, 0, 33, 19, 40, 33, 61, 40],
        vec![49, 10, 0, 0, 0, 38, 0, 0, 33, 61, 40],
        vec![33, 16, 12, 2, 0],
        vec![33, 16, 5, 32, 12, 5, 0],
        vec![33, 16, 37, 38, 0, 0, 39, 12, 2, 0],
        vec![29, 5, 0, 0, 0, 33, 61],
        vec![30, 7, 0, 0, 0, 33, 19, 33, 61],
        vec![48, 7, 0, 0, 0, 33, 61, 40],
    ];
    bodies.extend([
        vec![48, 0, 0, 0, 0],
        vec![1, 1, 49, 0, 0, 0, 0, 33, 19],
        vec![1, 1, 48, 0, 0, 0, 0, 33, 61],
        vec![1, 1, 49, 2, 0, 0, 0, 33, 61],
    ]);
    for field in [2, 5] {
        let mut pairs = vec![33, 16];
        pairs.extend([0; 18]);
        pairs.extend([46, 1, 0, 0, 0, 36, 12, field, 0]);
        bodies.push(pairs);
        bodies.push(vec![
            33, 16, 1, 1, 30, 13, 0, 0, 0, 1, 0, 33, 16, 12, field, 0,
        ]);
        bodies.push(vec![33, 16, 1, 1, 35, 0, 0, 0, 0, 1, 0, 12, field, 0]);
        bodies.push(vec![
            33, 16, 1, 1, 41, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 12, field, 0,
        ]);
    }
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        bodies.push(vec![
            33,
            (seed % 63) as u8,
            12,
            (seed >> 16) as u8 % 7,
            0,
            40,
        ])
    }
    for body in bodies {
        let code = Code {
            offset: raw.code.len() as u32,
            len: body.len() as u32,
        };
        raw.code.to_mut().extend(body);
        let plan = Plan::new(&raw);
        for snapshot in [false, true] {
            let _ = reads(&plan, code, snapshot);
        }
    }
}

#[test]
fn routespec_links() {
    let raw = contract::compile(
        r#"routes nav
  home "/"
  item "/items/:id"
component App
  derive current = top(nav).url
  view
    column
      link href=current
        text "Current"
      link href=top(nav).fragment
        text "Fragment"
      link href="/"
        text "Plain"
"#,
    )
    .unwrap();
    let plan = Plan::new(&raw);
    let links = shared_hrefs(&plan);
    assert_eq!(links.len(), 2);
    assert!(needed(&plan));
}

#[test]
fn routespec_href_decode() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    for body in [
        vec![255],
        vec![33],
        vec![33, 61, 255],
        vec![33, 19, 33],
        vec![1, 1, 255],
    ] {
        let code = Code {
            offset: raw.code.len() as u32,
            len: body.len() as u32,
        };
        raw.code.to_mut().extend(body);
        let plan = Plan::new(&raw);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            original_inputs::link(&plan, code)
        }));
        let mut packet = inputs(&plan, Some((Code::default(), None)), true);
        packet.0.truncate(packet.0.len() - 28);
        packet.row(40, 1, 2, 0, "", "", plan.code(code));
        save(17, packet, [result.map_or(2, |v| v as u8)]);
    }
}

// Capture hooks for admit (op 18) and reject (op 19). The answer is what
// the unmodified Rust decided: admit's input kind and site, and reject's
// full message and fix. Kinds: 1 query, 2 fragment, 3 url, 4 query or
// fragment. Sites are one-based with 0 for none.
fn url_kind(input: &str) -> u8 {
    match input {
        "query" => 1,
        "fragment" => 2,
        "url" => 3,
        "query or fragment" => 4,
        _ => unreachable!("{input}"),
    }
}

fn save_admit(plan: &Plan, snapshot: bool, answer: &Result<(), Box<Diagnostic>>) {
    let (kind, site) = match answer {
        Ok(()) => (0, 0u32),
        Err(d) => {
            let (owner, rest) = d.message.split_once(" needs URL ").unwrap();
            let input = rest.split_once(" binding lowering").unwrap().0;
            let site = owner.strip_prefix("Node ").map_or(0, |n| n.parse::<u32>().unwrap() + 1);
            (url_kind(input), site)
        }
    };
    let mut answer = vec![snapshot as u8, kind];
    answer.extend(site.to_le_bytes());
    save(18, inputs(plan, None, false), answer);
}

fn save_reject(input: &str, site: Option<usize>, d: &Diagnostic) {
    let owner = site.map_or_else(|| "A region".to_string(), |s| format!("Node {s}"));
    let base = format!("{owner} needs URL {input} binding lowering");
    let failure = d.message.strip_prefix(&base).unwrap();
    let failure = failure.strip_prefix("; ").unwrap_or(failure);
    let mut p = Packet::default();
    p.0.extend((url_kind(input) as u32).to_le_bytes());
    p.0.extend(site.map_or(0, |s| s as u32 + 1).to_le_bytes());
    p.0.extend(failure.as_bytes());
    save(19, p, format!("{}\0{}", d.message, d.fixes[0].title));
}

#[test]
fn routespec_admissions() {
    // A relative source path keeps provenance failures ("Source PATH lies
    // outside the app tree") the same on every machine. Cargo runs tests
    // in the package directory of the disposable tree.
    let dir = Path::new("routespec-admissions");
    std::fs::create_dir_all(dir).unwrap();
    let entry = dir.join("app.contract");
    for body in [
        "text \"plain\"",
        "text top(nav).url",
        "text top(nav).fragment",
        "column\n      text \"a\"\n      text top(nav).fragment",
        "column\n      if top(nav).url == \"/\":\n        text \"home\"",
        "column\n      if top(nav).fragment == \"abc\":\n        text \"anchor\"\n      text top(nav).url",
        "link href=top(nav).fragment\n      text \"Here\"",
    ] {
        let source = format!("routes nav\n  home \"/\"\ncomponent App\n  view\n    {body}\n");
        std::fs::write(&entry, source).unwrap();
        let (raw, map) = contract::compile_path_mapped(&entry).unwrap();
        let plan = Plan::new(&raw);
        for snapshot in [false, true] {
            let _ = admit(&plan, &map, dir, snapshot);
        }
        // An app root that does not hold the source makes provenance fail.
        let _ = admit(&plan, &map, Path::new("elsewhere/app"), false);
    }
}

// Bindings inside nested each-regions over the router's tabs and stack
// entries, and inside a match on an entry: reads resolve through arm
// frames (LoadItem, LoadBound) to Entry, list and option types.
#[test]
fn routespec_admissions_in_regions() {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("app.contract");
    let mut compiled = 0;
    for body in [
        "text e.url",
        "text e.fragment",
        "text e.name",
        "text t.name",
        "if e.fragment == \"x\"\n              text \"y\"",
        "if e.name == \"home\"\n              text e.url",
        "link href=e.url\n              text \"z\"",
        "link href=e.name\n              text \"z\"",
    ] {
        let source = format!(
            "routes nav\n  tab home \"/\"\n  tab away \"/away\"\n  notfound\ncomponent App\n  view\n    main navigationKey=`${{top(nav).id}}`\n      for t in nav.tabs key=t.name\n        for e in t.stack key=e.id\n          column navigationKey=`${{e.id}}`\n            {body}\n"
        );
        std::fs::write(&entry, source).unwrap();
        let Ok((raw, map)) = contract::compile_path_mapped(&entry) else {
            eprintln!("routespec_admissions_in_regions: {body:?} does not compile");
            continue;
        };
        compiled += 1;
        let plan = Plan::new(&raw);
        for snapshot in [false, true] {
            let _ = admit(&plan, &map, dir.path(), snapshot);
        }
        let _ = needed(&plan);
        let _ = shared_hrefs(&plan);
    }
    assert!(compiled >= 6, "only {compiled} region sources compiled");
}
