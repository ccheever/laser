//! Differential check of oracle_turns/fixture_text.lsrk against
//! web/tests/turn-correctness.rs's fixture text functions. check.py cuts
//! that file from `fn distinct_narrow_gates` to its end verbatim into the
//! marked line below, with the one `include_str!` of the covered-gates
//! fixture made absolute. A Rust panic is the verdict -2. Exits 1 at the
//! first disagreement and prints the case.
#![allow(dead_code)]
#[allow(dead_code, non_camel_case_types, unused_imports, clippy::all)]
mod k {
    include!("@ABI@/fixture_text.rs");
}
use std::path::Path;

// turn-correctness.rs, verbatim:
@CUT@

/// A deterministic generator, so a failure reproduces.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
}

fn fail(what: &str, case: &str, rust: &str, k: &str) -> ! {
    eprintln!("MISMATCH {what}\n case: {case:?}\n rust: {rust:?}\n k:    {k:?}");
    std::process::exit(1)
}

fn caught<T>(f: impl FnOnce() -> T) -> Result<T, i64> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| -2)
}

/// A K writer's text, or its negative result. dst and scratch are large
/// enough that -1 (short) means a K fault.
fn k_text(f: impl FnOnce(&mut [u8], &mut [u8]) -> i64) -> Result<String, i64> {
    let mut dst = vec![0u8; 1 << 21];
    let mut scratch = vec![0u8; 1 << 21];
    let n = f(&mut scratch, &mut dst);
    if n < 0 {
        return Err(n);
    }
    Ok(String::from_utf8_lossy(&dst[..n as usize]).into_owned())
}

fn same(what: &str, case: &str, rust: Result<String, i64>, k: Result<String, i64>) -> bool {
    if rust != k {
        fail(what, case, &format!("{rust:?}"), &format!("{k:?}"));
    }
    rust.is_err()
}

const TABS: &str = "      for tab in nav.tabs key=tab.name:\n        for visit in tab.stack key=visit.id:\n";
const PIECES: &[&str] = &[
    "a", "é", "x y", "", "\r", "text \"a\"", "\u{1F600}", "\t", "  ", "for row in members key=row:",
];
const INDENTS: &[&str] = &[
    "          ", "          ", "            ", "         ", "        ", "           ", "      ", "",
];
const ENDS: &[&str] = &["\n", "\n", "\n", "\r\n", "\r\n", "\r", ""];

/// A source around the tabs loop header: 0 to 2 headers and some visit
/// lines of mixed indent, line ends and characters.
fn loop_source(r: &mut Rng) -> String {
    let mut s = String::from(r.pick(&["view:\n", "", "  view:\n    main:\n", "é\n"]));
    let headers = [1, 1, 1, 1, 0, 2][r.below(6)];
    for h in 0..headers {
        s.push_str(TABS);
        for _ in 0..r.below(6) {
            s.push_str(r.pick(INDENTS));
            s.push_str(r.pick(PIECES));
            s.push_str(r.pick(PIECES));
            s.push_str(r.pick(ENDS));
        }
        if h == 0 && r.below(3) == 0 {
            s.push_str("      text \"after\"\n");
        }
    }
    s
}

const SNIPPETS: &[&str] = &[
    "  tab home \"/\"\n  tab search \"/search\"",
    "    nav = select(nav, name)",
    "component App:\n",
    "for row in members key=",
    "      text `${rows.length}` testId=\"loaded\"",
    TABS,
    "          column:\n",
    "  state count = 0",
];

/// A source of the rewrites' snippets, each 0 to 2 times, between filler.
fn rewrite_source(r: &mut Rng) -> String {
    let mut s = String::new();
    for snippet in SNIPPETS {
        for _ in 0..[1, 1, 1, 1, 0, 2][r.below(6)] {
            s.push_str(r.pick(&["\n", "x\n", "          row\n", ""]));
            s.push_str(snippet);
        }
    }
    s.push_str(r.pick(&["\n", "", "          tail\n"]));
    s
}

const READER: &[&str] = &[
    "[1]===\"zhome\"?m?[s1", "[1]===\"arm01\"?m?[s2", "[1]===\"arm02\"?m?[s3", "[1]===\"arm09\"?m?[s10",
    "[1]===\"arm10\"?m?[s11", "[1]===\"zhome\"?m?[s", ",", "]", ",", "]", "x", "s0", "s1", "s01",
    "S2", "s18446744073709551615", "s18446744073709551616", "s99999999999999999999", "é", "_",
    " ", "s", "1", "s2a", "a",
];

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let rust = Path::new("@RUST@");
    // Per function: cases compared, and of those where the Rust panics.
    let mut counts = std::collections::BTreeMap::<&str, (usize, usize)>::new();
    let mut tally = |what: &'static str, panicked: bool| {
        let row = counts.entry(what).or_default();
        row.0 += 1;
        row.1 += panicked as usize;
    };

    for arms in 0..=120usize {
        for distinct in [false, true] {
            let rust = caught(|| member_selector(arms, distinct));
            let k = k_text(|_, dst| k::web_turns_member_selector(arms as u32, distinct, dst).unwrap());
            tally("member_selector", same("member_selector", &format!("{arms} {distinct}"), rust, k));
        }
    }

    let mut fixtures = vec![];
    for dir in [rust.join("web/tests/fixtures"), rust.join("web/tests/routes")] {
        let mut paths: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if p.extension().is_some_and(|x| x == "contract") {
                fixtures.push(std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    let mut r = Rng(0x2545_f491_4f6c_dd1d);
    let mut sources: Vec<String> = fixtures.clone();
    for _ in 0..6000 {
        sources.push(loop_source(&mut r));
        sources.push(rewrite_source(&mut r));
    }
    for source in &sources {
        let s = source.as_str();
        let rust = caught(|| stack_visit_loop(s));
        let k = k_text(|_, dst| k::web_turns_stack_visit_loop(s.as_bytes(), dst).unwrap());
        tally("stack_visit_loop", same("stack_visit_loop", s, rust, k));
        let rust = caught(|| stack_members(s));
        let k = k_text(|scratch, dst| k::web_turns_stack_members(s.as_bytes(), scratch, dst).unwrap());
        tally("stack_members", same("stack_members", s, rust, k));
        let rust = caught(|| window_members(s));
        let k = k_text(|scratch, dst| k::web_turns_window_members(s.as_bytes(), scratch, dst).unwrap());
        tally("window_members", same("window_members", s, rust, k));
    }

    // replace_fixture: substrings of the sources (often repeated), and
    // short random texts.
    for i in 0..20000 {
        let (source, from) = if i % 2 == 0 {
            let s = &sources[r.below(sources.len())];
            let chars: Vec<char> = s.chars().collect();
            let a = r.below(chars.len() + 1);
            let b = (a + r.below(24)).min(chars.len());
            (s.clone(), chars[a..b].iter().collect::<String>())
        } else {
            let abc = ["a", "b", "\n", "é"];
            let s: String = (0..r.below(8)).map(|_| r.pick(&abc)).collect();
            let f: String = (0..r.below(3)).map(|_| r.pick(&abc)).collect();
            (s, f)
        };
        let to = r.pick(&["", "X", "é\n", "  state count = 0"]);
        let rust = caught(|| replace_fixture(&source, &from, to));
        let k = k_text(|_, dst| k::web_turns_replace_fixture(source.as_bytes(), from.as_bytes(), to.as_bytes(), dst).unwrap());
        tally("replace_fixture", same("replace_fixture", &format!("{source:?} {from:?} {to:?}"), rust, k));
    }

    let gates_fixture = std::fs::read_to_string(rust.join("web/tests/fixtures/covered-gates.contract")).unwrap();
    for gates in 0..=40usize {
        let rust = caught(|| gated_members(gates));
        let k = k_text(|scratch, dst| {
            k::web_turns_gated_members(gates_fixture.as_bytes(), gates as u32, scratch, dst).unwrap()
        });
        tally("gated_members", same("gated_members", &gates.to_string(), rust, k));
    }

    for _ in 0..20000 {
        let reader: String = (0..r.below(12)).map(|_| r.pick(READER)).collect();
        let gates = r.below(13);
        let rust = distinct_narrow_gates(&reader, gates);
        let k = k::web_turns_narrow_gates(reader.as_bytes(), gates as u32).unwrap();
        if rust != k {
            fail("distinct_narrow_gates", &format!("{reader} {gates}"), &rust.to_string(), &k.to_string());
        }
        tally("distinct_narrow_gates", false);
        if rust {
            tally("distinct_narrow_gates_true", false);
        }
        let rust = gate_references(&reader) as u64;
        let k = k::web_turns_gate_references(reader.as_bytes()).unwrap();
        if rust != k {
            fail("gate_references", &reader, &rust.to_string(), &k.to_string());
        }
        tally("gate_references", false);
    }
    // The member selectors as readers too.
    for arms in 0..=30usize {
        let reader = member_selector(arms, true);
        let rust = gate_references(&reader) as u64;
        let k = k::web_turns_gate_references(reader.as_bytes()).unwrap();
        if rust != k {
            fail("gate_references", &reader, &rust.to_string(), &k.to_string());
        }
    }
    let rows: Vec<String> = counts
        .iter()
        .map(|(k, (n, p))| format!("\"{k}\": [{n}, {p}]"))
        .collect();
    println!("{{{}}}", rows.join(", "));
}
