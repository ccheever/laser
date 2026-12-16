mod wire {
    use super::State;
    include!("adapter/cli.rs");
    include!("adapter/results.rs");

    pub fn completion(path: &str, line: &str) -> Result<State, State> {
        let mut rows = [T262Answer::default()];
        let mut payload = Vec::new();
        let action = accept(&mut rows, 0, 0, path, line, &mut payload);
        assert!(crate::ffi::t262_finished(&rows).unwrap());
        let state = project(rows[0], payload);
        match action {
            0 => Ok(state),
            1 => Err(state),
            _ => panic!("bad action {action}"),
        }
    }
    pub fn without_path(s: &State) -> String {
        encode(s)
    }
}
fn check_wire(s: &str, i: usize) {
    use exact_js_test262::cli::*;
    let path = "a";
    let tag = State::NAMES[i % 7];
    let line = match i % 4 {
        0 => format!("a\t{tag}\t{s}\t{s}"),
        1 => format!("a\t{s}"),
        2 => s.to_string(),
        _ => format!("a\t{tag}"),
    };
    assert_eq!(
        wire::read_reply(path, &line),
        read_reply(path, &line),
        "{line:?}"
    );
    assert_eq!(
        wire::completion(path, &line),
        read_reply(path, &line),
        "{line:?}"
    );
    let state = State::Refused(line.clone(), s.into());
    let encoded = reply(path, &state);
    assert_eq!(wire::reply(path, &state), encoded, "{line:?}");
    assert_eq!(wire::without_path(&state), &encoded[2..]);
}
fn wire_cases() {
    feature_groups();
    use exact_js_test262::cli::*;
    for (i, state) in [
        State::Passed,
        State::PassedStrict,
        State::Failed("bad\r\n1".into()),
        State::Refused("abc\td".into(), "y\nz".into()),
        State::Trapped("🔥".into()),
        State::TimedOut,
        State::Unsupported("x".into()),
    ]
    .iter()
    .enumerate()
    {
        let path = "test/a.js";
        let line = reply(path, state);
        let (a, b) = match state {
            State::Failed(s) | State::Trapped(s) | State::Unsupported(s) => (s.as_str(), ""),
            State::Refused(c, s) => (c.as_str(), s.as_str()),
            _ => ("", ""),
        };
        println!("pub fn test_wire_{i}() -> bool:\n\tvar d: FixedArray[u8,128]=fixed_new()\n\tvar r: FixedArray[u32,3]=fixed_new()\n\tlet n=t262_reply(path:{},with_path:true,tag:{i},a:{},b:{},edit dst:d.as_mut_slice())",bytes(path),bytes(a),bytes(b));
        println!("\tif not t262_eq(a:d.as_slice().take(n),b:{}): return false\n\treturn t262_read_reply(path:{},line:{},edit spans:r.as_mut_slice(),edit dst:d.as_mut_slice())=={i}",bytes(&line),bytes(path),bytes(&line));
    }
    for (i, line) in [
        "test/a.js\tpassed",
        "passed",
        "",
        "test/b.js",
        "test/b.js\tbad\n\x01\u{301}",
        "x\"\\\r\0",
    ]
    .iter()
    .enumerate()
    {
        let state = read_reply("test/b.js", line);
        let tag = if state.is_err() { 7 } else { 8 };
        let State::Trapped(msg) = state.unwrap_or_else(|s| s) else {
            unreachable!()
        };
        println!("pub fn test_wire_error_{i}() -> bool:\n\tvar d: FixedArray[u8,192]=fixed_new()\n\tvar r: FixedArray[u32,3]=fixed_new()\n\tlet n=t262_read_reply(path:b\"test/b.js\",line:{},edit spans:r.as_mut_slice(),edit dst:d.as_mut_slice())\n\treturn n=={tag} and t262_eq(a:d.as_slice().take(r[0]),b:{})",bytes(line),bytes(&msg));
    }
}

// Cross the top-40 boundary with duplicates, Unicode, and tied failures.
fn feature_groups() {
    use ffi::{T262Row, T262Span};
    for n in [0, 1, 39, 40, 41, 91] {
        let mut map = std::collections::BTreeMap::<String, [usize; 3]>::new();
        let mut data = vec![];
        let mut rows = vec![];
        for i in (0..n).rev() {
            let name = format!("f-α-{i}");
            for j in 0..=i % 9 {
                let tag = (i + j) % 7;
                map.entry(name.clone()).or_default()[tag.min(2) as usize] += 1;
                let lo = data.len() as u32;
                data.extend_from_slice(name.as_bytes());
                rows.push(T262Row {
                    key: T262Span {
                        lo,
                        hi: data.len() as u32,
                    },
                    tag,
                });
            }
        }
        let mut ranked: Vec<_> = map.iter().collect();
        ranked.sort_by(|a, b| b.1[2].cmp(&a.1[2]));
        let expected: String = ranked
            .iter()
            .take(40)
            .map(|(name, [a, b, c])| format!("| {name} | {a} | {b} | {c} |\n"))
            .collect();
        let mut dst = vec![0; expected.len()];
        let len = ffi::t262_features(&data, &rows, &mut vec![0; rows.len()], &mut dst).unwrap();
        assert_eq!(len as usize, expected.len());
        assert_eq!(dst, expected.as_bytes(), "{n} feature groups");
    }
}

fn worker_vectors() {
    use exact_js_test262::cli::read_reply;
    for (i, line) in [
        "x\tpassed",
        "x\tpassed-strict",
        "x\tfailed\tm",
        "x\trefused\twhy\tdetail\tmore",
        "x\ttrapped\tboom",
        "x\ttimed-out",
        "x\tunsupported\tf",
        "x\tbad",
        "y\tpassed",
        "x\trefused",
        "x\trefused\tX",
        "x\tfailed\t💡",
        "x\tpassed\tignored",
        "x\ttimed-out\tignored",
        "x\tfailed\tm\tignored",
    ]
    .iter()
    .enumerate()
    {
        let original = read_reply("x", line);
        let action = u32::from(original.is_err());
        let state = original.unwrap_or_else(|s| s);
        let (a, b) = match &state {
            State::Refused(a, b) => (a.as_str(), b.as_str()),
            State::Trapped(s) | State::Failed(s) | State::Unsupported(s) => (s.as_str(), ""),
            _ => ("", ""),
        };
        println!("pub fn test_jobs_answer_{i}() -> bool:\n\tvar r: FixedArray[T262Answer,1]=fixed_new()\n\tvar d: FixedArray[u8,128]=fixed_new()\n\tlet action=t262_accept(edit rows:r.as_mut_slice(),index:0,event:0,path:b\"x\",line:{},edit dst:d.as_mut_slice())",bytes(line));
        println!("\tif action!={action} or r[0].state!={} or r[0].split!={} or r[0].used!={}: return false\n\treturn t262_finished(r.as_slice()) and d.as_slice().eq_at(0,{})",state.index()+1,a.len(),a.len()+b.len(),bytes(&format!("{a}{b}")));
    }
}
