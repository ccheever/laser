#[test]
fn harvest() {
    let dir = std::path::PathBuf::from(std::env::var_os("CHECKS_VECTOR_DIR").unwrap());
    let mut v = Vec::new();
    // Keep the supplied test's actual paths and text, including the non-runtime controls.
    let test = include_str!("checks/tests.rs");
    let case = test.split("fn seeded_new_package_substitute_in_runtime_is_refused()").nth(1).unwrap();
    for line in case.lines().filter_map(|line| line.trim().strip_prefix("repo.write(")) {
        let (p, t) = line.strip_suffix(");").unwrap().split_once(", ").unwrap();
        v.push((serde_json::from_str::<String>(p).unwrap(), serde_json::from_str::<String>(t).unwrap()));
    }
    for path in ["session/", "web/", "painted/", "engine/", "host/", "apple/", "engine", "/web/", "apple2/", "hostile/", "Web/", ""] {
        for text in ["", "\r\nAgentClip\r\nAgentContacts AgentStore\nAgentLibrary\nAgentAttestation\nAgentAgeRange",
                     "AgentCalendar\r", "AAgentClip AgentClip_ éAgentStore AgentStoreβ", "@exact/A @exact/0 @exact/- @exact/", "@exact/a", "@exact/z", "@exact/{ @exact/`",
                     "日AgentClip\n🦀AgentClip🦀\nAgentClip\u{301}\n\u{200d}AgentStore\nAgentClip\0",
                     "no hit\n @exact/a\n\n AgentStore\nAgentClip\n@exact/a-b\n"] {
            v.push((path.to_owned(), text.to_owned()));
        }
    }
    let mut seed = 17u32;
    for _ in 0..64 {
        let mut t = String::new();
        for _ in 0..8 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            t.push_str(["AgentClip", "AgentStore", " ", "!", "\n", "\r", "@exact/x", ".", "Agent", "é", "0", "9", "A", "Z", "_", "z"][(seed>>28) as usize]);
        }
        v.push(("web/file".into(), t));
    }
    let mut json = String::new();
    for (p,t) in v {
        let mut r = CheckReport::default();
        substitutes::scan(&p,&t,&mut r);
        let lines = r.findings.iter().map(|f| {
            assert_eq!((&f.file, f.category.as_str(), f.command.as_str()), (&p, "package-substitute", "scripts/gate check"));
            f.line
        }).collect::<Vec<_>>();
        json.push_str(&serde_json::to_string(&(p,t,lines)).unwrap());
        json.push('\n');
    }
    fs::write(dir.join("substitutes.jsonl"),json).unwrap();
    // regex's Unicode word property differs from char::is_alphanumeric.
    let word=Regex::new(r"\w").unwrap();
    let mut active=false;
    let mut edges=String::new();
    for i in 0u32..=0x10ffff {
        let hit=char::from_u32(i).is_some_and(|c| word.is_match(c.encode_utf8(&mut [0;4])));
        if hit != active {
            for b in &i.to_le_bytes()[..3] { edges.push_str(&format!("\\x{b:02x}")); }
            active=hit;
        }
    }
    fs::write(dir.join("word.lsrk"),format!("// Alternating start and end scalars for regex Unicode word boundaries. See oracle/harvest.rs.\nconst LO_CHECKS_WORD: Slice[u8]=b\"{edges}\"\n")).unwrap();
}
