use exact_js_test262::totals as reference;
mod report {
    use super::State;
    use std::collections::BTreeMap;
    use std::fmt::Write;
    type Counts = [usize; 7];
    #[derive(Default)]
    pub struct Totals {
        pub dirs: BTreeMap<String, Counts>,
        passing: BTreeMap<String, [Vec<String>; 2]>,
        reasons: BTreeMap<String, usize>,
        selected: usize,
    }
    include!("adapter/totals.rs");
}
fn report_cases() {
    let states = [
        State::Passed,
        State::PassedStrict,
        State::Failed("123 4 'abc' N6".into()),
        State::Refused("s2.unsupported".into(), "x 12 'abc'".into()),
        State::Trapped("\x60foo\x60 \"xx\" \n\0\twhy   ".into()),
        State::TimedOut,
        State::Unsupported("Feature 123 \u{2003}".into()),
        State::Failed("é".repeat(140)),
        State::Failed("abc'xxx".into()),
    ];
    let mut a = reference::Totals::default();
    let mut b = report::Totals::default();
    for (i, state) in states.iter().enumerate() {
        let (code, s) = match state {
            State::Failed(s) | State::Unsupported(s) | State::Trapped(s) => ("", s.as_str()),
            State::Refused(c, s) => (c.as_str(), s.as_str()),
            _ => ("", ""),
        };
        let r = reference::reason(state);
        let n = r.as_ref().map_or(-1, |s| s.len() as i64);
        println!("pub fn test_report_reason_{i}() -> bool:\n\tvar d: FixedArray[u8,512]=fixed_new()\n\tlet n=t262_reason(tag:{},code:{},text:{},edit dst:d.as_mut_slice())\n\treturn n=={n} and d.as_slice().eq_at(0,{})",state.index(),bytes(code),bytes(s),bytes(&r.unwrap_or_default()));
    }
    for (i, p) in [
        "test/a/b/x.js",
        "test/aa/zzz.js",
        "test/a/x.js/y",
        "test/a/",
        "a/b/c",
        "x.js",
        "test/",
        "test//.js",
    ]
    .iter()
    .enumerate()
    {
        let dir = reference::directory(p);
        println!("pub fn test_report_dir_{i}() -> bool:\n\tlet s={}\n\tlet r=t262_directory(s)\n\treturn t262_eq(a:s.take(as_u32(r)).tail(as_u32(r>>32)),b:{})",bytes(p),bytes(&dir));
    }
    for (i, names) in [vec![], vec!["z"], vec!["c", "a", "b", "a", "aa", ""]]
        .into_iter()
        .enumerate()
    {
        let mut total = 0;
        println!("pub fn test_report_names_{i}() -> bool:\n\tvar d: FixedArray[u8,16]=fixed_new()\n\tvar h: FixedArray[u32,7]=fixed_new()\n\tvar ids: FixedArray[u32,7]=fixed_new()\n\tvar b: FixedArray[u8,32]=fixed_new()");
        for (j, s) in names.iter().enumerate() {
            total += s.len();
            println!("\th[{}]={total}", j + 1);
        }
        let got = reference::names_digest(&names.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        println!("\tif not t262_names_digest(data:{},ends:h.as_slice().take({}),edit ids:ids.as_mut_slice(),edit buf:b.as_mut_slice(),edit dst:d.as_mut_slice()): return false\n\treturn d.as_slice().eq_at(0,{})",bytes(&names.join("")),names.len()+1,bytes(&got));
    }
    for i in 0..512 {
        let p = format!("test/a/{}/{}.js", i % 7, 511 - i);
        let state = &states[i % states.len()];
        a.add(&p, state);
        b.add(&p, state);
        if i < 32 || i % 23 == 0 {
            assert_eq!(a.dirs, b.dirs);
            assert_eq!(a.areas(), b.areas());
            assert_eq!(a.ranked(), b.ranked());
            assert_eq!(a.counted(), b.counted());
            assert_eq!(a.ledger("abc"), b.ledger("abc"));
            assert_eq!(
                reference::Totals::table(&a.dirs),
                report::Totals::table(&b.dirs)
            );
            for text in [
                "".to_string(),
                "# comment\nabsent \t 1 0\n".into(),
                a.ledger("abc"),
                a.ledger("abc").replace("a/1 ", "a/1 999 "),
            ] {
                assert_eq!(a.compare(&text), b.compare(&text));
            }
        }
    }
}
