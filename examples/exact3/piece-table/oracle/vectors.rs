include!("paths.rs");
include!("capture.rs");
use exact_piece_table as rust;
fn is_counted(path: &str) -> bool {
    let value = rust::is_counted(path);
    vector(format!("pt_counted({})=={value}", blob(path.as_bytes())));
    value
}
fn source_lines(file: &str, text: &str) -> usize {
    let n = rust::source_lines(file, text);
    vector(format!(
        "pt_lines(file: {}, text: {})=={n}",
        blob(file.as_bytes()),
        blob(text.as_bytes())
    ));
    n
}
fn emit(
    op: u32,
    old: &str,
    new: &str,
    msg: &str,
    ret: &str,
    paths: &str,
    result: Result<String, String>,
) {
    let failed = result.is_err();
    let bytes = result.unwrap_or_else(|err| err);
    let status = u64::from(u32::try_from(bytes.len()).unwrap()) + (u64::from(failed) << 32);
    let [a, z, m, r, f, want] = [old, new, msg, ret, paths, &bytes].map(|s| blob(s.as_bytes()));
    vector(format!("pt_replay(op: {op}, a: {a}, z: {z}, msg: {m}, ret: {r}, files: {f}, status: {status}, want: {want})"));
}
fn validate(s: &str) -> Result<(), String> {
    let r = rust::validate(s);
    emit(1, "", s, "", "", "", r.clone().map(|_| String::new()));
    r
}
fn ceilings(s: &str) -> Result<std::collections::BTreeMap<String, usize>, String> {
    let r = rust::ceilings(s);
    emit(
        2,
        "",
        s,
        "",
        "",
        "",
        r.clone().map(|m| {
            m.into_iter()
                .map(|(k, v)| format!("{}\0{v}\0", escape(&k)))
                .collect()
        }),
    );
    r
}
fn transition(a: &str, z: &str) -> Result<(), String> {
    let r = rust::transition(a, z);
    emit(3, a, z, "", "", "", r.clone().map(|_| String::new()));
    r
}
fn extra() {
    let mut x = 314159u32;
    for path in [
        ".rs",
        "f.test.ts",
        "a/x_tests.rs",
        "f.mjs",
        "f.h",
        "a/b/c.swift",
        "tests.rs",
        "a.rs",
    ] {
        is_counted(path);
    }
    let files = "a\0a/b/f\0a/c/x\0ab";
    for i in 0..16 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = format!(
            "[[piece]]\npath='a'\nceiling={}\n[[piece]]\npath='a/b'\nceiling=12\n",
            x % 25
        );
        let z = format!(
            "[[piece]]\npath='a'\nceiling={}\n[[piece]]\npath='a/c'\nceiling=10\n",
            x % 32
        );
        let msg = if i % 2 == 0 { "Ceiling-Reason: ok" } else { "" };
        let ret = if i % 3 == 0 { "a/b" } else { "" };
        let r =
            rust::revision_transition_retiring(&a, &z, msg, &ret.split_terminator('\0').collect())
                .unwrap();
        let mut out = String::new();
        for f in &r.failures {
            out += f;
            out.push('\0');
        }
        out.push('\x01');
        for (k, v) in &r.checked_ceilings {
            out += &format!("{}\0{v}\0", escape(&k));
        }
        out.push('\x01');
        for path in files.split('\0') {
            out += r.source_owner(path).unwrap_or("\x01");
            out.push('\0');
        }
        emit(4, &a, &z, msg, ret, files, Ok(out));
        source_lines("a.rs", &format!("/*{}*/\n\"a\n//x\n\"\n'😀'", x));
    }
    let _=ceilings("[[piece]]\npath='p'\nceiling=9223372036854775807\ngrow=[[9223372036854775807,'a'],[1,'b']]\n");
    for v in [
        "",
        "01",
        "9223372036854775808",
        "-9223372036854775809",
        "18446744073709551616",
        "3.5",
        "1979-05-27",
        "1e-9",
        "nan",
        "inf",
    ] {
        let _ = ceilings(&format!("[[piece]]\npath='p'\nceiling={v}\n"));
    }
    for v in [
        "1.0",
        "-3e-7",
        "1979-05-27T07:32:00Z",
        "2024-02-29",
        "07:32:00.1",
    ] {
        let _ = ceilings(&format!("piece=[{{path='p',ceiling=4,metadata={v}}}]"));
    }
    let a = "[[piece]]\npath='p'\nceiling=1\ngrow=[[2,'extra']]\nmeta.name='k'\nmeta.flags=[1,2]\n";
    let b = "[['piece']]\npath='p'\nceiling=3\ngrow=[]\n[piece.meta]\nflags=[1,2]\nname='k'\n";
    let _ = transition(a, b);
    let _ = transition(a, &b.replace("'k'", "'z'"));
    let _ = ceilings("piece=[{path='a',ceiling=3,foo.a=[1,2],foo.b=true}]");
    let _ =
        ceilings("[[piece]]\npath='a'\nceiling=2\n[[piece.info]]\nb=true\n[[piece.info]]\nb=false");
    let path = "root\0\x01\x022";
    let table = r#"[[piece]]
path="root\u0000\u0001\u00022"
ceiling=5"#;
    let _ = ceilings(table);
    let rev = rust::revision_transition("", table, "").unwrap();
    let file = format!("{path}/child");
    let wire = format!("{}\0", escape(&file));
    let owner = rev.source_owner(&file).unwrap();
    let limit = rev.checked_ceilings[path];
    emit(
        4,
        "",
        table,
        "",
        "",
        &wire,
        Ok(format!(
            "\x01{}\0{limit}\0\x01{}\0",
            escape(path),
            escape(owner)
        )),
    );
    let missing = rust::revision_transition(table, "", "").unwrap();
    emit(
        4,
        table,
        "",
        "",
        "",
        "",
        Ok(format!("{}\0\x01\x01", escape(&missing.failures[0]))),
    );
    let retired =
        rust::revision_transition_retiring(table, "", "", &[path].into_iter().collect()).unwrap();
    assert!(retired.failures.is_empty() && retired.checked_ceilings.is_empty());
    emit(
        4,
        table,
        "",
        "",
        &escape(path),
        "",
        Ok("\x01\x01".to_string()),
    );
    assert_eq!(unescape(&escape(path)), path);
    for (x, y) in [
        ("1.20", "12e-1"),
        ("1.0", "1.00000000000000001"),
        ("1.0", "1.0000000000000002"),
        ("9007199254740992.0", "9007199254740993.0"),
        ("9007199254740994.0", "9007199254740995.0"),
        ("+0.0", "-0e2"),
        ("-13.5", "1.35e1"),
        ("1.0", "1.1"),
        ("nan", "nan"),
        ("1_000.1", "10001e-1"),
    ] {
        let a = format!("[[piece]]\npath='p'\nceiling=1\ngrow=[[2,'a']]\nmeta={x}");
        let b = format!("[[piece]]\npath='p'\nceiling=3\ngrow=[]\nmeta={y}");
        let _ = transition(&a, &b);
    }
    let _ = validate("[[piece]]\npath='p'\nceiling=[\n");
    edges();
}

fn edges() {
    let growing = "[[piece]]\npath='x'\nceiling=3\ngrow=[[1,'a']]";
    let edited = "[[piece]]\npath='x'\nceiling=3\ngrow=[[1,'b']]";
    let smaller = "[[piece]]\npath='x'\nceiling=2";
    let same = "[[piece]]\npath='x'\nceiling=4";
    let why = "Ceiling-Reason: ok";
    for (a, z, msg) in [
        ("", growing, ""),
        (growing, same, ""),
        (growing, smaller, why),
        (growing, same, why),
        (growing, edited, ""),
        (same, growing, ""),
        (growing, growing, ""),
        ("piece=1", "", ""),
        ("", "piece=1", ""),
    ] {
        let result = rust::revision_transition(a, z, msg).map(|r| {
            let mut wire = String::new();
            for e in r.failures {
                wire += &format!("{}\0", escape(&e));
            }
            wire.push('\x01');
            for (k, v) in r.checked_ceilings {
                wire += &format!("{}\0{v}\0", escape(&k));
            }
            wire.push('\x01');
            wire
        });
        emit(4, a, z, msg, "", "", result);
    }
    for s in [
        "[[piece]]\npath='x'",
        "[[piece]]\npath=2",
        "[[piece]]",
        "[[piece]]\npath='x'\ngrow=[]",
        "\n\n\n\n\n\n\n[[piece]]\n path = 'x' \nceiling=\n",
        "piece=[{path='x',ceiling=2, meta={key='v'}}]",
    ] {
        let _ = validate(s);
    }
    for s in ["ceiling=3", "", "ceiling=-1", "ceiling=0\ngrow=[[-1,'a']]"] {
        let result = rust::ceiling(s.parse().unwrap())
            .map(|n| n.map(|v| v.to_string()).unwrap_or_default())
            .map_err(str::to_owned);
        emit(0, "", s, "", "", "", result);
    }
    let a = format!("{growing}\nmeta.key=2");
    for tail in ["other.key=2", "meta.key=3", "meta.key=2"] {
        let _ = transition(&a, &format!("{same}\ngrow=[]\n{tail}"));
    }
    // transition reads after first. The revision API reads before first.
    let malformed = "[[piece]]\npath=2";
    for (a, z) in [("piece=1", malformed), (malformed, "piece=1")] {
        let _ = transition(a, z);
        emit(
            4,
            a,
            z,
            "",
            "",
            "",
            rust::revision_transition(a, z, "").map(|_| String::new()),
        );
    }
    for tail in [
        "",
        "ceiling=-1",
        "ceiling=0\ngrow=[[-1,'x']]",
        "ceiling=0\ngrow=[[-1,' ']]",
    ] {
        let _ = validate(&format!("{same}\n[[piece]]\npath='x'\n{tail}"));
    }
    for growth in [
        "[[9223372036854775807,'x'],[1,'y']]",
        "[[9223372036854775807,'x'],[2,'y']]",
        "[[9223372036854775807,'x'],[2,'y'],[-1,'z']]",
        "[[9223372036854775807,'x'],[2,' ']]",
        "[[9223372036854775807,'x'],[9223372036854775807,'x']]",
        "[[-9223372036854775808,'x']]",
        "[[-9223372036854775808,'x'],[1,'y']]",
    ] {
        let s = format!("ceiling=9223372036854775807\ngrow={growth}");
        let result = rust::ceiling(s.parse().unwrap())
            .map(|n| n.unwrap().to_string())
            .map_err(str::to_owned);
        emit(0, "", &s, "", "", "", result);
    }
    let after = "[[piece]]\npath = \"\\u0001\"\nceiling = 10\n";
    let rev = rust::revision_transition("", after, "").unwrap();
    let mut queries = String::new();
    let mut results = format!(
        "\x01{}\0{}\0\x01",
        escape("\u{1}"),
        rev.checked_ceilings["\u{1}"]
    );
    for file in ["unowned/file.rs", "\u{1}", "\u{1}/file.rs"] {
        queries += &format!("{}\0", escape(file));
        results += &rev
            .source_owner(file)
            .map(escape)
            .unwrap_or_else(|| "\x01".to_string());
        results.push('\0');
    }
    emit(4, "", after, "", "", &queries, Ok(results));
    let before = "[[piece]]\npath='x'\nceiling=10\ngrow=[[2,'a']]";
    for n in [11, 12, 13] {
        let _ = transition(
            before,
            &format!("[[piece]]\npath='x'\nceiling={n}\ngrow=[]"),
        );
    }
    let _=validate("[[piece]]\r\npath='r1/p320'\r\nceiling=320\r\nlabel=\"\"\"\r\nline\r\r\n320\"\"\"\r\n");
    for depth in [79,80,81,85,100] {
        let _=validate(&format!("[[piece]]\npath='x'\nceiling=3\nmeta = {}0{}", "[".repeat(depth),"]".repeat(depth)));
    }

    audit_three();
    diagnostics();
    let _ = validate("[piece]\npath = 'a'\n");
    for token in ["-170141183460469231731687303715884105728",
                  "-170141183460469231731687303715884105727",
                  "-170141183460469231731687303715884105729",
                  "18446744073709551615", "18446744073709551616",
                  "340282366920938463463374607431768211455",
                  "340282366920938463463374607431768211456"] {
        let _ = validate(&format!("[[piece]]\npath = \"a\"\nceiling = 1\nk = {token}\n"));
    }
    for growth in [
        "[2,'z'],[2,'z'],[1,'a']",
        "[2,'b'],[1,'a'],[2,'b'],[0,'a']",
        "[2,'b'],[1,'a'],[2,'a'],[0,'a'],[2,'c']",
        "[2,1979-05-27],[2,'1979-05-26'],[2,'1979-05-27']",
        "[2,'1979-05-27'],[2,1979-05-27],[2,1979-05-26]",
        "[1,1979-05-27],[1,1979-05-28],[1,'1979-05-27x'],[1,'']",
        "[1,1979-05-27],[1,1979-05-28],[1,'1979-05-27x'],[1,'1979']",
    ] {
        let _=validate(&format!("[[piece]]\npath='a'\nceiling=1\ngrow=[{growth}]\n"));
    }
    for paths in ["zayb", "zyxwvutsr", "zxaxza", "bba", "baab", "zaybxcdhw", "abcde", "azaz"] {
        let text:String=paths.chars().map(|c|format!("[[piece]]\npath='{c}'\nceiling={}\n", c as u32)).collect();
        let _=ceilings(&text);
        let _=validate(&(text+"[[piece]]\nceiling=-1\n"));
    }
    let _=validate("[[piece]]\npath='a'\n[[piece]]\npath='a'\nceiling=-1\n");
}

fn audit_three() {
    let before = "[[piece]]\npath = \"a\"\nceiling = 1\n";
    let after = "[[piece]]\npath = \"a\"\nceiling = 2\n";
    for (n, token) in ["99999999999999999999", "0x", "0o", "0b"].iter().enumerate() {
        let bad = format!("z = {token}\n[[piece]]\npath = \"first\"\nceiling = {token}\n");
        let _ = validate(&bad);
        if n <= 1 {
            let _ = ceilings(&bad);
            let _ = transition("", &bad);
            for retired in ["", "absent\0"] {
                let answer = if retired.is_empty() {
                    rust::revision_transition("", &bad, "")
                } else {
                    rust::revision_transition_retiring("", &bad, "", &["absent"].into_iter().collect())
                };
                emit(4, "", &bad, "", retired, "", answer.map(|_| String::new()));
            }
        }
    }
    for reason in ["\r", "\r\n", "\u{200a}", "\u{200b}", "\u{2009}", "\u{e}", "\u{8}", "\t", "\u{c}", "\rwhy", "why"] {
        let message = format!("Ceiling-Reason:{reason}");
        let answer = rust::revision_transition(before, after, &message).map(|r| {
            let mut result = String::new();
            for error in r.failures { result += &format!("{}\0", escape(&error)); }
            result.push('\x01');
            for (path, limit) in r.checked_ceilings { result += &format!("{}\0{limit}\0", escape(&path)); }
            result.push('\x01');
            result
        });
        emit(4,before,after,&message,"","",answer);
        let escaped = reason.replace('\r',"\\r").replace('\n',"\\n").replace('\u{e}',"\\u000E").replace('\u{8}',"\\b").replace('\u{c}',"\\f");
        let _=validate(&format!("{before}grow = [[1, \"{escaped}\"]]\n"));
    }
    for dir in ["test", "tests", "testsx", "testss"] {
        is_counted(&format!("{dir}/lib.rs"));
    }
    for close in ["#", "##", "###"] {
        source_lines("x.rs", &format!("r##\"text\"{close}\n// comment\n"));
    }
    for value in ["0xG","0b2","0o8","0x1G","","1.0.0","'unfinished","\"unfinished","01","0.", "truex","falsex","false","true","0.5","0xAB","0o7","0b1"] {
        let _ = validate(&format!("[[piece]]\npath = 'a'\nceiling = {value}"));
    }
    for text in ["path = 'x'\npath = 'y'", "\"日\" = 99999999999999999999", "x = 1\r\nx = 2\r\n", "a = [", "a = [[", "a = [[1]", "[[piece]]\npath=' x '\nceiling = 0x"] {
        let _ = validate(text);
    }
    for gap in [" ", "\n"] {
        let _ = validate(&format!("x={}{gap}[", "[".repeat(80)));
    }
    for key in ["name", "path", "paths"] {
        let _ = validate(&format!("[[piece]]\n{key}='first'\npath='second'\nceiling=01"));
    }
    for text in ["x=01", "x=falsee", "x=0xG", "x=[0b2", "x=[1,0o8", "x=[0b2]", "x=[1,0o8]", "x=[ 0xG", "x=[ 10", "x=[ 10]"] {
        let _ = validate(text);
    }
}

// Exercise real parser failures in place of fabricated parser offsets.
fn diagnostics(){
    for s in ["x\r","x\r\n","[[ [","=","0","","18446744073709551615","[","x=0xG","[0b2","1,0o8","1\n0xG","1 0xG","10xG","[[]\n","trueX","word","a.b=1\na.b=2","a=0b","a=0x","a=0o","a=1e999","a=1_","a=1\nb=\u{1}","a=\"é","[table\n","a=[[[[","q='\\'","path='foo' #comment\n?","[[piece]]\npath=\u{200a}'☃'\u{200a}\nx=?","[[piece]]\npath='a'\nx=0x\n[[piece]]\npath='b'","[[piece]]\nx=0b\npath='after'","x=1 # [[piece]]\nx=2","\u{2009}path = \'é\' \r\n=1","path=\"'foo'\"\n[","path=''\nx=?","xpath='no'\nx=?"] {let _=validate(s);}
    for n in [79,80,81,100] {
        let _=validate(&"[".repeat(n));
        let _=validate(&format!("x={}1{}", "[".repeat(n), "]".repeat(n)));
        let _=validate(&format!("{}[","x".repeat(n)));
    }
    for r in ["2000-01-01","12:35:00","2000-01-01T12:00:00Z","false","'x',2","[1]"]{
        let s=format!("[[piece]]\npath='x'\nceiling=1\ngrow=[[1,{r}]]");
        let _=validate(&s);
    }
}
