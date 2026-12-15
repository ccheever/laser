#![allow(dead_code)]
// Derives are confined to the unmodified Rust side of this comparison.
include!(concat!(env!("LIBDIR"), "/types.rs"));
use toml::Value;
mod k {
    include!(env!("BINDINGS"));
}

fn generated(id: u32, seed: u64) -> String {
    let n = seed >> 8;
    let x = match seed % 17 {
        0 => format!("'s{n}'"),
        1 => "true".into(),
        2 => format!("-{}", 1 + n % 5000),
        3 => format!("{}", n % 400),
        4 => "''".into(),
        5 => "{}".into(),
        6 => "[]".into(),
        7 => "[1]".into(),
        8 => "2000-02-29T23:59:60Z".into(),
        9 => format!("{}.5", n % 500),
        10 => "'é'".into(),
        11 => "['a','b']".into(),
        12 => "[{name='a'}]".into(),
        13 => format!("'{}'", "q".repeat((n % 60) as usize)),
        14 => "false".into(),
        15 => "1_000".into(),
        _ => "\"a\\nb\"".into(),
    };
    let mode = (seed >> 20) % 12;
    let m=match id{
        0|1=>{let mut a=format!("package_id='dev.{n}'\nkind='first-party'\nproviders=[]\nslices=[{{name='a'}}]\n");
            match mode {
                0=>a.push_str("shapes=[{name='S',fields=[{name='z',type={kind='list',item={kind='string'}}}]}]"),
                1=>a.push_str("allowed_profiles=['app-store','enterprise']"),
                2=>a=format!("package_id={x}\nkind='first-party'\nslices=[]\nproviders=[]"),
                3=>a=format!("kind='wrong-{n}'"),4=>a=format!("slices=[{{name={x}}}]"),
                5=>a=format!("providers=[{{name='a{n}'}}]"),
                6=>a.push_str("operations=[{name='op',slice='a',affinity='main',result={kind='unit'}}]"),
                7=>a.push_str("slices_extra=[{id=1}]\n[[enums]]\nname='Color'\nmembers=['red']"),
                8=>a.push_str(&format!("doc={x}")),9=>a.push_str("response_predicates=[{name='p',operation='a',op='eq',lhs={kind='int-lit',value=1},rhs={kind='bool-lit',value=false}}]"),
                10=>a=format!("package_id='p{n}'\nkind='app-local'"),
                _=>a.push_str("views=[]\n[[published_values]]\nname='x'\nslice='a'\ntype.kind='bool'")
            }a},
        2=>match mode{
            0=>format!("bad{n}=1"),1=>format!("app=[{{directory={x}}}]"),2=>format!("app=[{{directory='app{n}',llp='a'}}]"),
            3=>format!("app=[{{directory='a',llp='a',errors={{x={x}}}}}]"),
            4=>format!("app=[{{path='bad{n}'}}]"),5=>format!("app={x}"),
            6=>format!("[[app]]\nllp='a'\ndirectory='x'\n[app.errors]\n'x.y'={n}"),
            _=>format!("[[app]]\nllp='issue'\ndirectory='a{n}'\nerrors.a={n}\n[[app]]\nllp='a'\ndirectory='b'\nerrors={{}}")},
        3=>match mode{
            0=>format!("version={x}\npackage=[]"),1=>format!("version=4\npackage=[{{name={x}}}]"),
            2=>format!("version=4\npackage=[{{name='a',version='1',dependencies=[{x}]}}]"),
            3=>format!("version={}",4294967296+n),4=>format!("package=[{{name='a',version='v{n}'}}]"),
            _=>format!("version=4\n[[package]]\nname='lib{n}'\nversion='1.0'\ndependencies=['a','b']\nsource='local'\nunknown=1970-01-01")},
        4=>match mode{
            0=>format!("bad{n}=false"),1=>format!("check={x}"),2=>format!("check='a'\ngate={x}"),
            3=>format!("check='a'\npaths=[{x}]"),4=>format!("check='a'\nbudget_ms={x}"),
            5=>format!("check='a'\nplatform='bad{n}'"),6=>format!("check='a'\nreadings_ms=[{n}]"),
            7=>format!("check='a'\nawaited.reason='r{n}'"),
            _=>format!("check='run{n}'\npaths=['a','b']\nplatform='linux'\nhourly_seconds={}\nreason=1970-01-01\nreadings_ms=[1,2,3,4,5]\n[awaited]\nreason='r'\nuntil='next'",n%500)},
        5=>match mode{
            0=>String::new(),1=>format!("unknown{n}=true"),2=>format!("settings.selection_margin_ms={x}"),
            3=>format!("settings.hourly_resources.a=[{x}]"),4=>format!("settings.bad{n}=4"),
            _=>format!("[settings]\nsimulator_limit={n}\nhourly_resources.linux=['s']\nhourly_builds.tool='app{n}'")},
        6=>match mode{
            0=>format!("owner=[{{owner='a{n}'}}]"),1=>format!("owner=[{{owner='a',path={x}}}]"),
            2=>format!("owner=[{{extra{n}=true}}]"),3=>format!("owner=[{{owner='x',path='q',prose={x}}}]"),
            _=>format!("[[owner]]\npath='pkg/{n}'\nowner='cli'\nprose=true\n[[shared]]\nfile='f'\narray='a'\nkey='k'")},
        7=>match mode{
            0=>format!("x{n}=true"),1=>format!("vendor=[{{path={x}}}]"),2=>format!("generator=[{{name='a{n}'}}]"),
            3=>format!("generator=[{{name='lib',command=[{x}],outputs=[]}}]"),
            _=>format!("[[generator]]\nname='gen{n}'\ncommand=['build']\noutputs=['x']\n[[vendor]]\npath='x'")},
        9=>match mode{
            0=>format!("unknown{n}=true"),1=>format!("defect={x}"),2=>format!("defect=[{{id='a',class={x}}}]"),
            3=>format!("defect=[{{unit='u',other{n}=true}}]"),
            _=>format!("[[defect]]\nid='id{n}'\nclass='c'\nplatform='p'\nunit='u'\nseed='s'\nexpect='e'")},
        10=>match mode{
            0=>format!("grow={x}"),1=>format!("grow=[[{x},'r']]"),2=>format!("grow=[[1,{x}]]"),
            3=>format!("grow=[[{n}]]"),4=>format!("grow=[[{n},'b',0]]"),5=>format!("grow=[{x}]"),
            _=>format!("ceiling=4\ngrow=[[{n},'a'],[-5,'t{n}']]")},
        11=>match mode{
            0=>format!("other{n}=true"),1=>format!("check={x}"),2=>format!("check='x'\npaths=[{x}]"),
            3=>format!("check='x'\nbudget_ms={x}"),4=>format!("check='x'\nreadings_ms=[{n}]"),
            5=>format!("check='x'\nreadings_ms=[1,2,3,4,5,{n}]"),
            _=>format!("check='run{n}'\nmeasured_ms={n}\nprepare='t'\npackage='app'\nplatform='ignored'\ngate=1")},
        12=>match mode{
            0=>format!("a{n}={{}}"),1=>format!("a{n}={{reason={x}}}"),2=>format!("a{n}.hits=[{x}]"),
            3=>format!("a{n}.other=3"),_=>format!("[x{n}]\nreason='tool'\nhits=['src']")},
        _=>match mode{
            0=>format!("wrong{n}=false"),1=>format!("exemption=[{{path={x}}}]"),2=>format!("exemption=[{{path='x{n}',category='a'}}]"),
            3=>format!("exemption=[{{path='x{n}',category='a',line_pattern='r',reason={x}}}]"),
            _=>format!("[[exemption]]\npath='lib{n}'\ncategory='error'\nline_pattern='a'\nreason='test'")},
    };
    match seed % 31 {
        0 => format!("{m}\nbad="),
        1 => format!("{m}\nbad=1__2"),
        2 => format!("{m}\n[bad"),
        3 => format!("{m}\nbad='a{}'", char::from((n % 32) as u8)),
        4 => m.replace('\n', "\r\n"),
        _ => m,
    }
}

fn rendered(rows: &[u32], text: &[u8]) -> Value {
    fn read(rows: &[u32], t: &[u8], at: &mut usize, parent: usize) -> Value {
        let n = *at;
        let r = &rows[n..n + 10];
        assert_eq!(r[0] as usize, parent);
        *at += 10;
        let bits = r[4] as u64 | ((r[5] as u64) << 32);
        let string = |p: u32, len: u32| {
            String::from_utf8(t[p as usize..(p + len) as usize].to_vec()).unwrap()
        };
        match r[3] {
            1 => {
                let mut tab = toml::Table::new();
                for _ in 0..r[4] {
                    let key = string(rows[*at + 1], rows[*at + 2]);
                    assert!(tab.insert(key, read(rows, t, at, n)).is_none());
                }
                Value::Table(tab)
            }
            5 => Value::Array((0..r[4]).map(|_| read(rows, t, at, n)).collect()),
            7 => Value::Integer(bits as i64),
            8 => Value::Float(f64::from_bits(bits)),
            9 => Value::Boolean(bits != 0),
            14 => Value::String(string(r[4], r[5])),
            _ => panic!("unknown projected tag"),
        }
    }
    let mut at = 0;
    let result = read(rows, text, &mut at, 0);
    assert_eq!(at, rows.len());
    result
}

fn check(id: u32, s: &str) -> bool {
    let rust = reference(id, s);
    let doc = s.as_bytes();
    let mut events = vec![0; 16 * (s.len() + 2)];
    let mut t = vec![0; s.len()];
    let used = k::base_toml_sorted(doc, &mut events, &mut t).unwrap();
    let mut output = vec![0; s.len() * 4 + 1024];
    let mut slots = vec![0; 100];
    let actual = if used < 0 {
        let n = k::base_toml_diagnostic(doc, &events, true, &mut output).unwrap();
        Err(String::from_utf8_lossy(&output[..n as usize]).into_owned())
    } else {
        loop {
            let n = k::base_toml_project(
                doc,
                &events[..used as usize],
                &t,
                id,
                &mut slots,
                &mut output,
            )
            .unwrap_or_else(|x| panic!("{s:?} {x:?}"));
            if n < 0 {
                let span=(slots[2]==1).then_some(slots[0] as usize..slots[1] as usize);
                assert_eq!(span,rust.as_ref().unwrap_err().span(),"schema {id}, {s:?}");
                break Err(String::from_utf8_lossy(&output[..-n as usize]).into_owned());
            }
            if n > 0 {
                break Ok(rendered(&slots[..n as usize], &output));
            }
            slots.resize(slots.len() * 2, 0);
            output.resize(output.len() * 2, 0);
        }
    };
    assert_eq!(
        actual,
        rust.map_err(|e| e.to_string()),
        "schema {id}, document {s:?}"
    );
    actual.is_ok()
}

fn cases() -> Vec<(u32, String)> {
    let mut cases = vec![];
    for id in 0..13 {
        for i in 0..12 {
            let seed = (i << 20) + 100;
            cases.push((id, generated(id, seed)));
        }
    }
    for (id,s) in [
        (10,"grow=[[1,2001-01-01]]"),(10,"grow=[[1,0]]"),(10,"grow=[[]]"),(10,"grow=[[true,'']]"),
        (11,"check=1"),(11,"budget_ms=-1"),(11,"check=2001-01-01"),
        (4,r#"budget_ms="\b\f\e\u0001\u0300""#),(4,r#"budget_ms="é\u200D""#),
        (4,"check=1.2345678901234567"), (4,"check=1e-15"),
        (4,"check='q'\nreadings_ms=[1,2,3,4]"),
        (6,"owner=[{path='x',owner='y'}]"),
        (0,"shapes=[{fields=[{name='x',type={kind='int',min='bad'}}]}]"),
        (0,"kind='app-local'\npackage_id=32"),
        (0,"kind={}\n"),(0,"kind={x={},y={}}"),(0,"kind=true"),(0,"kind=0"),
        (0,"package_id=2.0"),(0,"package_id=false"),(0,"package_id=[1]"),
        (0,"package_id=12:00"),(0,"package_id=1.5"),(0,"slices=[{}]"),
        (0,"slices=[{name='s',grants=[{kind='bad'}]}]"),
        (0,"slices=[{name='s',grants=[{}]}]"),
        (0,"shapes=[{fields=[{type=2}]}]"),
        (0,"kind='app-local'\npackage_id='a'\nslices=[]\nproviders=[{name='q',targets=[{target='macos',supported=true}]}]"),
        (0,"kind='app-local'\npackage_id='x'\nslices=[]\nproviders=[]\nstreams=[{name='a',slice='s',item={kind='bool'},contract={kind='latest-value'}}]"),
        (1,"kind='unknown'"),(2,"app=[{errors={x=-1}}]"),(2,"app=[{errors=1}]"),
        (2,"app=[{errors=true}]"),(2,"app=2"),(3,"version=-1"),
        (4,"check='x'\nreadings_ms=[1,2,3,4,5,6]"),(4,"check='x'\ngate='a'"),
        (4,"budget_ms=-1"),(4,"check='x'\nunavailable_exit=-2147483648"),
        (4,"unavailable_exit=2147483648"),(4,"unavailable_exit=-2147483649"),
        (4,"check='x'\nhourly_seconds=0.5"), (4,"check='x'\nplatform='macos'"),
        (4,"check='x'\nplatform={linux={}}"),(4,"readings_ms='x'"),
        (4,"paths='abc'"),(4,"hourly_seconds='bad'"),(4,"platform='bad'"),
        (4,"budget_ms=\"a\\t\\n\\r\\\"\\\\\\u0000\""),(6,"owner=[{path='x',owner='y',prose=false}]"),
    ]{cases.push((id,s.into()))}
    cases
}
fn literal(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("\\x{b:02x}")).collect()
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("vectors") {
        for (i, (id, s)) in cases().into_iter().enumerate() {
            let (valid, want) = match reference(id, &s) {
                Ok(v) => ("true", toml::to_string(&v).unwrap()),
                Err(e) => ("false", e.to_string()),
            };
            println!("pub fn test_projection_{i}() -> bool:\n\treturn bp_verify(schema: {id}, doc: b\"{}\", valid: {valid}, want: b\"{}\")",literal(&s),literal(&want));
        }
        return;
    }
    let mut root = [0; 16];
    assert_eq!(k::base_toml_sorted(b"", &mut root, &mut []).unwrap(), 16);
    for (id, expected) in [(12, 10), (13, 0)] {
        assert_eq!(k::base_toml_project(b"", &root, b"", id, &mut [0; 10], &mut [0; 512]).unwrap(), expected);
    }
    for (id, s) in cases() {
        check(id, &s);
    }
    let root = std::path::PathBuf::from(std::env::var("RUST_TREE").unwrap());
    let mut real = vec![
        (9, root.join("defects/defects.toml")),
        (12, root.join("loop/tables/tool-path-exceptions.toml")),
        (2, root.join("apps/ahead.toml")),
        (3, root.join("Cargo.lock")),
        (5, root.join("loop/tables/units.toml")),
        (6, root.join("owners.toml")),
        (7, root.join("loop/tables/revision.toml")),
        (8, root.join("loop/tables/privacy-exemptions.toml")),
    ];
    for entry in root.join("loop/tables/units").read_dir().unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|x| x == "toml") {
            real.push((4, p))
        }
    }
    for (id, p) in &real {
        let s = std::fs::read_to_string(p).unwrap();
        check(*id, &s);
    }
    println!("real typed documents {} mismatch 0", real.len());

    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for id in 0..13 {
        let mut seed = 0x5159e21u64;
        let mut valid = 0;
        for _ in 0..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            valid += check(id, &generated(id, seed)) as usize;
        }
        println!("schema {id} documents {n} valid {valid} mismatch 0");
    }
}
