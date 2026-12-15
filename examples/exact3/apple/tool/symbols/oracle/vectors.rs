mod v0;
include!("common.rs");

fn record(op: u32, input: &[u8], x: u64, y: u64, result: &[u8]) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("actual.tsv")
        .unwrap();
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    writeln!(file, "{op}\t{x}\t{y}\t{}\t{}", hex(input), hex(result)).unwrap();
}

#[test]
fn grammar() {
    let corpus = include_str!("ledger_tests.rs");
    let mut cases = vec![];
    for suffix in corpus.split("__R").skip(1) {
        let name = suffix.split(['\\', '"', ' ']).next().unwrap();
        cases.push(format!("__R{name}"));
    }
    for s in [
        "",
        "not",
        "__R",
        "__RC",
        "__RC0",
        "__R0C1a$copy",
        "__RCu2_é",
        "__RC1é",
        "__RCs_3std",
        "__RCsazAZ09_1a",
        "__RCs!_1a",
        "__RCsZZZZZZZZZZZZ_1a",
        "__RMC3stdm",
        "__RYmC3std",
        "__RIC1aB0_E",
        "__RC1aB_",
        "__RB_",
        "__RC1aC1bC1c",
        "__RC1aB2_",
        "__RC1aB3_",
        "__RC1aC0",
        "__RC1aQ",
        "__RIC4DEL!B2_E",
        "__RN",
        "__RNC",
        "__RC999999999999999999999x",
        "__RC1_0",
        "__RXs0_C1aNvC1b1fC1c",
        "__RINvC1a0NvC1b0NtC1c0NvC1d0EC1g",
    ] {
        cases.push(s.into());
    }
    for kind in [
        "L_",
        "Kp",
        "KQp",
        "KRp",
        "KATppEE",
        "KVC1aU",
        "KVC1aTppE",
        "KVC1aS1xjaf_E",
        "KVC1aZ",
        "Kjnaf_",
        "Kj_",
        "KjA_",
        "Kj",
        "KpKB3_",
        "Abj1_",
        "Sm",
        "Pm",
        "Om",
        "RL_b",
        "Qm",
        "TNvC1b0NtC1c1xE",
        "FG_UKCmEC1x",
        "FK1xEu",
        "FENvC1x1y",
        "DG_C1ap1xC1bEL_",
        "DEL_",
        "DE",
        "DCL_",
        "DCE",
        "KVC1a",
        "L",
        "G",
        "IC1aC1bE",
        "INvC1a1bNvC1c0E",
        "INSC1x1aNvC1c1fE",
        "Kj1_B3_",
        "B0_",
        "B1_",
        "Bz_",
        "B_",
        "Bz",
        "KBR_",
    ] {
        cases.push(format!("__RIC1x{kind}E"));
    }
    for c in b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_" {
        cases.push(format!("__RIC1x{}E", *c as char));
        cases.push(format!("__RCs{}_1y", *c as char));
    }
    for s in cases {
        record(1, s.as_bytes(), 0, 0, &named(&s));
    }
}

use exact_apple_tool::{ledger as lt, Result};
use lt::{rust_crate, Held, Ledger, BUILD_PATHS, UNOWNED};

fn of_link_map(map: &[u8], n: u64) -> Result<Ledger> {
    let r = lt::of_link_map(map, n);
    record(2, map, n, 0, &reply(&r, ledger_bytes));
    r
}
fn live_symbols(map: &[u8]) -> Result<Vec<&[u8]>> {
    let r = lt::live_symbols(map);
    record(3, map, 0, 0, &reply(&r, |names| live_bytes(map, names)));
    r
}
fn group(name: &str, path: &str) -> String {
    let mut input = vec![];
    string(&mut input, name.as_bytes());
    input.extend(path.as_bytes());
    let map = format!("# Object files:\n[0] {path}\n# Symbols:\nx\t1\t[0] {name}");
    let rows = lt::of_link_map(map.as_bytes(), 1).unwrap();
    let g = rows.into_iter().find(|(_, v)| *v == 1).unwrap().0;
    record(4, &input, 0, 0, g.as_bytes());
    g
}
fn components(m: &Ledger) -> Ledger {
    let r = lt::components(m);
    record(5, &ledger_bytes(m), 0, 0, &ledger_bytes(&r));
    r
}
fn executable_bytes(m: &Ledger) -> u64 {
    let n = lt::executable_bytes(m);
    record(6, &ledger_bytes(m), 0, 0, &n.to_le_bytes());
    n
}
fn check(app: &str, m: &Ledger, r: &Ledger, x: u64, y: u64) -> Vec<String> {
    let mut buf = vec![];
    string(&mut buf, app.as_bytes());
    string(&mut buf, &ledger_bytes(m));
    buf.extend(ledger_bytes(r));
    let result = lt::check(app, m, r, x, y);
    record(7, &buf, x, y, &strings(&result));
    result
}

#[derive(Default, Debug, PartialEq)]
struct Forbidden {
    objects: Vec<String>,
    crates: Vec<Held>,
    sentinels: Vec<String>,
    unread: Option<(usize, u64, String)>,
}
impl Forbidden {
    fn rust(&self) -> lt::Forbidden {
        lt::Forbidden {
            objects: self.objects.clone(),
            crates: self.crates.clone(),
            sentinels: self.sentinels.clone(),
            unread: self.unread.clone(),
        }
    }
    fn findings(&self) -> Vec<String> {
        let f = self.rust();
        let v = f.findings();
        record(9, &report(&f), 0, 0, &strings(&v));
        v
    }
    fn copied_engine_findings(&self) -> Vec<String> {
        let f = self.rust();
        let v = f.copied_engine_findings();
        record(10, &report(&f), 0, 0, &strings(&v));
        v
    }
    fn named_only(&self) -> Vec<String> {
        let f = self.rust();
        let v = f.named_only();
        record(11, &report(&f), 0, 0, &strings(&v));
        v
    }
    fn table(&self) -> String {
        let f = self.rust();
        let v = f.table();
        record(12, &report(&f), 0, 0, v.as_bytes());
        v
    }
}
fn forbidden(map: &[u8]) -> Forbidden {
    let f = lt::forbidden(map);
    record(8, map, 0, 0, &report(&f));
    Forbidden {
        objects: f.objects,
        crates: f.crates,
        sentinels: f.sentinels,
        unread: f.unread,
    }
}

#[path = "ledger_tests.rs"]
mod tests;

#[test]
fn extra_maps() {
    for map in [b"".as_slice(),b"# Symbols:\nx\t1\t[1] missing",b"# Object files:\nx0] bad\n# Symbols:\nx\t1\t[0] x",b"# Symbols:\nx\t00\t[+] \xff",
        b"# Object files:\r\n[+1] /old\r\n[1] /new/./\r\n[0] b\n# Symbols:\r\nx\t0x0x+1\t[1] n\r\nx\t2\t[0] z\n",
        b"# Object files:\n[0] a\n# Symbols:\nx\tffffffffffffffff\t[0] a",
        b"# Object files:\n[4294967295] a\n# Symbols:\nx\t1\t[4294967295] a",
        b"# Object files:\n[4294967296] a\n# Symbols:\nx\t1\t[4294967296] a",
        b"# Object files:\n[ 1 ] b\n[ 0 ] x\n[ 2 ] a\n# Symbols:\nx\t1\t[2] x\nx\t1\t[0] y\nx\t1\t[1] z",
        b"# Symbols:\n\t0x\t[0] \xff\nx\t10000000000000000\t[0] x\nx\t+\t[0] z",
        b"# Symbols:\n# Address\n\t\t[] \xff\n\t\t[] x\n# Address\n",
        b"# Symbols:\n\n\x0b\x00\t\r\x7f\x01\"\\\xff\xe2\x82", b"# Symbols:\n# Address\n",
        b"# Symbols:\n\t\t[] ",b"# Symbols:\n\t\t[]x",b"# Symbols:\n\t\t[",b"# Symbols:\n\t\t[1]xX",
        "# Symbols:\n\u{301}\u{2028}💜\u{10ffff}".as_bytes()] {
        for n in [0,1,3,u64::MAX] {let _=of_link_map(map,n);}
        let _=live_symbols(map);
    }
    for obj in [
        "x.dylib",
        "x.tbd",
        "/x.framework/a",
        "/compiler_builtins.a(x)",
        "libExactTransport.a(a)",
        "libExactVectors.a(a)",
        "a.a(x)",
        "dir/f/./",
        "/",
        "",
        ".",
        "..",
        "/a/..",
        "a/ExactHello.1.o",
        "linker synthesized",
    ] {
        for name in ["x", "__ZN1a", "literal string: exact3/generated/a.rs"] {
            group(name, obj);
        }
    }
    let m: Ledger = [
        ("a".into(), 0),
        ("b".into(), 2),
        ("swift:".into(), 15),
        ("swift".into(), 20),
        ("swift:n".into(), 1),
        ("resource:".into(), 4),
    ]
    .into();
    components(&m);
    executable_bytes(&m);
    check(
        "α",
        &m,
        &[("b".into(), 2), ("c".into(), 0), ("swift".into(), 35)].into(),
        38,
        42,
    );
}

#[test]
fn rules() {
    let mut all = String::new();
    let mut map = "# Object files:\n".to_string();
    let mut names = String::new();
    for (group, keys) in lt::FORBIDDEN {
        for key in *keys {
            all += &format!("{group} {key}\n");
            map += &format!("] /x/{key}-0123456789ABCDEF.o\n");
            for ext in ["", "x"] {
                let n = format!("{key}{ext}");
                names += &format!("a\t2\t[0] __ZN{}{n}\n", n.len());
            }
        }
    }
    let mut sent = String::new();
    for (group, frag) in lt::SENTINELS {
        sent += &format!("{group} {frag}\n");
        names += &format!("a\t1\t{frag}{frag}\na\t?\t{frag}\n");
    }
    for (i, v) in [lt::UNOWNED, lt::BUILD_PATHS, &all, &sent]
        .iter()
        .enumerate()
    {
        record(13, &[], i as u64, 0, v.as_bytes());
    }
    map+="] std-0123456789ABCDEg.o\n] std-0123456789ABCDE.o\n] std-0123456789ABCDEF0.o\n] std-0123456789ABCDEF\n# Symbols:\n";
    map += &names;
    map+="a\t4\t__R!!\na\t7\t__R\na\t9\t__ZN17h0123456789abcdefE.42\na\t3\t__ZN17h0123456789ABCDEFZ\na\t4\t__RIC1xNvC5taffy0E\na\tF\t__RIC1xC5taffyE";
    let f = forbidden(map.as_bytes());
    f.findings();
    f.copied_engine_findings();
    f.named_only();
    f.table();
    Forbidden::default().table();
    for s in [
        "__ZN17h0123456789abcdefE",
        "__ZN17h0123456789abcdefE!",
        "__ZN17h0123456789abcdeE",
        "__ZN17h0123456789abcdef0E",
        "__ZN17h0123456789ABCDEFE",
        "__ZN17h0123456789abcdegE",
        "__ZN17h0123456789abcdefF",
        "__RC3std",
        "__RIC1xNvC3std0NvC5taffy0E",
        "__RIC1xC3stdNvC5taffy0E",
    ] {
        forbidden(format!("# Symbols:\na\tzz\t{s}").as_bytes());
    }
}
mod files;

fn base62(mut n: u64) -> String {
    if n == 0 {
        return "_".into();
    }
    n -= 1;
    let mut digits = vec![];
    loop {
        digits.push(
            b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"[(n % 62) as usize],
        );
        n /= 62;
        if n == 0 {
            break;
        }
    }
    digits.reverse();
    String::from_utf8(digits).unwrap() + "_"
}

#[test]
fn reference_boundaries() {
    for depth in [1, 63, 64, 65] {
        // Embed a chain in the defining identifier and follow it as the instance.
        let mut body = "C3std".to_string();
        let mut prev = 6;
        for _ in 1..depth {
            let next = 6 + body.len() as u64;
            body += &format!("B{}", base62(prev));
            prev = next;
        }
        while body.len() < 1000 {
            body.push('x');
        }
        let sym = format!("__RC1000_{body}B{}", base62(prev));
        let answer = named(&sym);
        assert_eq!(answer.is_empty(), depth > 64);
        record(1, sym.as_bytes(), 0, 0, &answer);
    }
    for s in ["__RB2_C1a", "__RIC4DEL!B2_E", "__RCsSHUFFLE_3std"] {
        record(1, s.as_bytes(), 0, 0, &named(s));
    }
    let max = format!("__RCs{}3std", base62(u64::MAX));
    record(1, max.as_bytes(), 0, 0, &named(&max));
    // lYGhA16ahyf is u64::MAX before the disambiguator's final +1.
    for digits in ["lYGhA16ahyf", "lYGhA16ahyg"] {
        let s = format!("__RCs{digits}_3std");
        let answer = named(&s);
        assert!(answer.is_empty());
        record(1, s.as_bytes(), 0, 0, &answer);
    }
}

#[test]
fn ordered_ceilings() {
    let measured: Ledger = [
        ("".into(), 0),
        ("a".into(), 1),
        ("aa".into(), 3),
        ("ab".into(), 5),
        ("resource:É".into(), 8),
        ("swift:Transport".into(), 13),
        ("swift:Vectors".into(), 21),
        ("中".into(), 34),
    ]
    .into();
    let recorded: Ledger = [
        ("".into(), 0),
        ("ab".into(), 4),
        ("resource:É".into(), 8),
        ("swift".into(), 34),
        ("中".into(), 33),
        ("🌲".into(), u64::MAX),
    ]
    .into();
    let exe = executable_bytes(&measured);
    let total = measured.values().sum();
    let grouped = components(&measured);
    check("app", &measured, &recorded, exe, total);
    check("app", &measured, &grouped, exe, total);
    check("app", &Ledger::new(), &recorded, 0, 0);
}

#[test]
fn wrapping_link_and_ledger_totals() {
    for extra in [0, 1, 2] {
        let map = format!(
            "# Object files:\n[1] /t/a.o\n# Symbols:\n0\t0xFFFFFFFFFFFFFFFF\t[1] _a\n0\t0x{extra}\t[1] _b\n"
        );
        let _ = of_link_map(map.as_bytes(), 5);
        let _ = of_link_map(map.as_bytes(), u64::MAX);
        let rows: Ledger = [
            ("swift:A".into(), u64::MAX),
            ("swift:B".into(), extra),
        ]
        .into();
        let grouped = components(&rows);
        let exe = executable_bytes(&rows);
        check("app", &rows, &grouped, exe, exe);
        check("app", &rows, &Ledger::new(), 5, 5);

        let mut raw = String::from("# Symbols:\n");
        for symbol in ["__RC3std", "__RIC1xNvC3std0E", "__RIC1xC3stdE", "__R!"] {
            raw += &format!("0\tFFFFFFFFFFFFFFFF\t[1] {symbol}\n0\t{extra}\t[1] {symbol}\n");
        }
        let report = forbidden(raw.as_bytes());
        report.findings();
        report.table();
    }
}

#[test]
fn public_table_width_and_totals() {
    for name in ["u", "ü", "e\u{301}", "中🌲", "12345678901234ü", "123456789012345ü", "1234567890123456ü"] {
        let report = Forbidden {
            crates: vec![Held { group: "app", name, owned: 3, inlined: 0, named: 0 }],
            ..Default::default()
        };
        report.table();
    }
    for extra in [0, 1, 2] {
        let report = Forbidden {
            crates: [u64::MAX, extra]
                .into_iter()
                .map(|n| Held { group: "app", name: "ü", owned: n, inlined: n, named: n })
                .collect(),
            ..Default::default()
        };
        report.table();
    }
}
