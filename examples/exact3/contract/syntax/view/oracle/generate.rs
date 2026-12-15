// Paired public parser and private predicate checks, in one process. All
// grammar cases carry a unique ordinal, including those rejected by Rust.
const SEED: u64 = 1139;
fn next(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed as usize
}
fn skips() {
    let mut pending = (1u64 << 35) - 2;
    for (src, pos) in [("::x", 1), (":hover", 1)] {
        let expected = observed::view_probes(src, pos);
        assert_eq!(adapted::view_probes(src, pos), expected);
        let hit = adapted::view_hits();
        for op in [32, 33] {
            if hit & (1 << op) == 0 {
                continue;
            }
            adapted::view_skip(op);
            if adapted::view_probes(src, pos) != expected {
                pending &= !(1 << op);
            }
            assert_eq!(adapted::view_hits() & (1 << op), 0);
            adapted::view_skip(0);
        }
    }
    let bytes = std::fs::read("cases.bin").unwrap();
    let mut rest = bytes.as_slice();
    while !rest.is_empty() && pending != 0 {
        let len = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        let src = std::str::from_utf8(&rest[16..16 + len]).unwrap();
        rest = &rest[16 + len..];
        let expected = format!("{:?}", contract_syntax::parse_source_partial_raw(src, 77));
        let answer = || format!("{:?}", adapted::parse_source_partial_raw(src, 77));
        assert_eq!(answer(), expected, "{src:?}");
        let hits = adapted::view_hits() & pending;
        for op in 1..=34 {
            if hits & (1 << op) == 0 {
                continue;
            }
            adapted::view_skip(op);
            if answer() != expected {
                pending &= !(1 << op);
            }
            assert_eq!(adapted::view_hits() & (1 << op), 0);
            adapted::view_skip(0);
        }
    }
    assert_eq!(pending, 0, "undetected skip mask {pending:#x}");
    println!("skips {}", ((1u64 << 35) - 2 - pending).count_ones());
}
fn grammar(i: usize, seed: &mut u64) -> String {
    let r = next(seed);
    let name = if i % 65536 == 0 {
        "a".repeat(65535)
    } else {
        format!("x{i}")
    };
    let word = [
        "", "a", "if", "_", "x", "f", "name", "foo-bar", "é", "K", "雪",
    ][next(seed) % 11];
    let value = [
        "", "-0", "1.25", "0%", "100%", "101%", "1px", "\"\"", "\"雪\"", "true", "x", "y()", "x +",
        "\"a\nb\"", "\"\\n\"", "(1)", "yes", "{", "@",
    ][next(seed) % 19];
    let state = [
        ":active",
        "::selection",
        ":hover",
        "::after",
        "::",
        ":focus",
        "::slider-track",
        ":checked",
        ":active::slider-thumb",
        ":checked::selection",
    ][next(seed) % 10];
    let tag = [
        "h1",
        "h6",
        "h7",
        "h0",
        "text",
        "Child()",
        "h2 aria-level=1",
        "/- text",
        "h3",
        "h4",
        "h5",
        "h1 role=\"heading\" aria-level=2",
        "h6 aria-level=1 role=\"banner\"",
    ][next(seed) % 13];
    let block = ["", ":", " {", "\n", " "][next(seed) % 5];
    let mut s = match r % 21 {
        0 => format!("theme:\n  {name}={value}\n  {word}={value}"),
        1 => format!("color-profile --{name} src={value} {word}=\"{i}\""),
        2 | 3 => format!(
            "{} {name}\n  {word}={value}\n  {state}:\n    x=1",
            if r % 21 == 2 { "atom" } else { "decoration" }
        ),
        4 => format!("keyframes {name}\n  {}%,{value} {word}=0", r % 104),
        5 => format!("style {name}(){block}\n  {state}:\n    {word}={value}"),
        6 => format!("component {name}\n  parts:\n    {word}: paint {word}\n    {word}:"),
        7 => format!("use {{ {name},\n  {word} as X\n}} from {value}"),
        8 => format!("app {name} uses [http({value}), {word},]"),
        9 => {
            format!("component {name}\n  query q = from a in xs order by {word} desc limit {value}")
        }
        10 => format!("component {name}\n  chrome{block}\n    {word}={value}\n    title={value}"),
        11 => format!("component {name}\n  fragment item({word}):\n    {tag} {value}"),
        12 => format!("data {name}: {word} = {value}"),
        13 => format!(
            "fn {name}() -> number:\n  let {word} = {value}\n  if x:\n    1\n  else:\n    2"
        ),
        14 => format!("assert {name}():\n  do tap({value})\n  expect {word} === 1"),
        15 => format!("preview \"{name}\"({word}={value}):\n  {tag} x"),
        16 => format!("api {name}:\n  url \"{word}///\"\n  source a() -> T:\n    get {value}"),
        17 => format!("component {name}\n  resource r = {word}.index() as shape T"),
        _ => {
            let mut s = format!("component {name}\n  view:\n");
            let mut indent = "    ".to_string();
            for _ in 0..next(seed) % 5 {
                let item =
                    ["Child()", "if x", "for x in xs key=x", "text", "if true"][next(seed) % 5];
                s.push_str(&format!("{indent}{item}:\n"));
                indent.push_str("  ");
            }
            if r % 21 == 18 {
                s.push_str(&format!(
                    "{indent}match x:\n{indent}  case some({word}){block}\n"
                ));
                indent.push_str("    ")
            }
            s.push_str(&format!("{indent}{tag} {value}"));
            s
        }
    };
    if i % 256 == 1 {
        s.push_str("\nassert ");
        s.push(char::from(u8::try_from((i / 256) % 256).unwrap()))
    }
    if r & 1 == 0 {
        s.push('\n')
    }
    if r & 4 != 0 {
        s = s.replace('\n', "\r\n")
    }
    s
}
fn portfolio(i: usize, seed: &mut u64) -> String {
    let r = next(seed);
    let level = 1 + r % 6;
    let pct = next(seed) % 101;
    let word = ["alpha", "beta", "key", "value", "fill", "ink"][next(seed) % 6];
    let state = ["active", "hover", "focus", "disabled", "checked"][next(seed) % 5];
    let part = [
        "placeholder",
        "selection",
        "backdrop",
        "slider-fill",
        "slider-thumb",
    ][next(seed) % 5];
    let value = ["0", "1.25", "\"a\"", "\"雪\"", "\"\""][next(seed) % 5];
    let arm = if r % 3 == 0 { "=>" } else { ":" };
    let mut s = format!(
        r#"use {{ A{i}, B as C }} from "lib"
app App{i}
theme:
  {word}="{i}"
color-profile --p{i} src="x"
decoration D{i} {word}={value}
atom A{i} {word}={value}
keyframes K{i}
  from,{pct}% x={value}
style S{i}:
  ::{part}:
    {word}={value}
  :{state}:
    y=2
data v{i}: number = 1
api Net{i}:
  url "x"
  source index() -> T
fn f{i}() -> number:
  let y = {i}
  y
assert f{i}() === {i}
preview "P{i}":
  text "{i}"
component R{i}
  resource r = Net{i}.index() as shape T
component F{i}
  fragment item(x):
    text x
component Q{i}
  query q = from x in xs limit {i}
component C{i}
  chrome:
    title="{i}"
component X{i}
  parts:
    surface: paint
component V{i}
  view:
    h{level} "{i}"
    Child(x={i})
    if x:
      text {i}
    for x in xs key=x:
      text x
    match x:
      case some(v):
        text v
      case none:
        text "no"
component M{i}
  action go():
    match x:
      case some(y){arm}
        x=y
      case none:
        x=0
"#
    );
    if i % 2 == 0 {
        s = s.replace('\n', "\r\n")
    }
    s
}

fn main() {
    skips();
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let worker = std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(move || check(1, n))
        .unwrap();
    let (mut hits, invalid, errors, mixed_errors) = check(0, n);
    let (other, bad, failed, mixed_failed) = worker.join().unwrap();
    for op in 1..hits.len() {
        hits[op] += other[op];
        assert_eq!(hits[op], n, "operation {op}");
    }
    let invalid = invalid + bad;
    let errors = errors + failed;
    let mixed_errors = mixed_errors + mixed_failed;
    println!(
        "seed {SEED}
raw {n}
mixed {n}
cst {n}
probes {n}
bytes {n}
invalid {invalid}
errors {errors}
mixed_errors {mixed_errors}
hits {hits:?}"
    );
}
fn check(start: usize, n: usize) -> ([usize; 35], usize, usize, usize) {
    let mut mixed_errors = 0;

    let mut hits = [0usize; 35];
    let mut invalid = 0;
    let mut errors = 0;
    let mut tokens = [0; 11];
    tokens[0] = 9;
    for i in (start..n).step_by(2) {
        let mut seed = SEED.wrapping_add(i as u64).wrapping_mul(0x9e3779b97f4a7c15);
        let src = grammar(i, &mut seed);
        let sid = if i % 2 == 0 {
            u32::MAX
        } else {
            i.try_into().unwrap()
        };
        let doc = portfolio(i, &mut seed);
        let raw = contract_syntax::parse_source_partial_raw(&doc, sid);
        errors += usize::from(raw.is_err());
        assert_eq!(
            format!("{raw:?}"),
            format!("{:?}", adapted::parse_source_partial_raw(&doc, sid)),
            "raw seed={SEED} i={i} {doc:?}"
        );
        let h = adapted::view_hits();
        assert_eq!(
            h & 0x7fff_fffe,
            0x7fff_fffe,
            "missing production {h:#x} seed={SEED} i={i} {doc:?}"
        );
        let mixed = contract_syntax::parse_source_partial_raw(&src, sid);
        mixed_errors += usize::from(mixed.is_err());
        assert_eq!(
            format!("{mixed:?}"),
            format!("{:?}", adapted::parse_source_partial_raw(&src, sid)),
            "mixed seed={SEED} i={i} {src:?}"
        );
        assert_eq!(
            format!("{:?}", contract_syntax::parse_cst(&src)),
            format!("{:?}", adapted::parse_cst(&src)),
            "cst seed={SEED} i={i} {src:?}"
        );
        let prefix =
            ["::", ":", "", ": ", ":: ", ":0 ", ":\n", "(", ": 1 ", "+ "][next(&mut seed) % 10];
        let probe = format!("{prefix}p{i}\n  0\n");
        let pos = next(&mut seed);
        assert_eq!(
            observed::view_probes(&probe, pos),
            adapted::view_probes(&probe, pos),
            "probe seed={SEED} i={i} {probe:?} pos={pos}"
        );
        let h = h | adapted::view_hits();
        for (op, count) in hits.iter_mut().enumerate() {
            *count += usize::from(h & (1 << op) != 0);
        }
        // Rust's parser only accepts str. At its byte boundary compare the
        // UTF-8 refusal with std, using an unknown opcode after validation.
        let mut bytes = next(&mut seed).to_le_bytes();
        bytes[0] = (i / 8).to_le_bytes()[0];
        let b = if i % 4 == 0 {
            src.as_bytes()
        } else {
            &bytes[..i % 8 + 1]
        };
        let status = view_ffi::cs_view_step(
            0,
            0,
            &tokens,
            b,
            &mut [0; 32],
            &mut [],
            &[],
            &[],
            &[],
            &mut [],
            &mut [],
        )
        .unwrap()
        .status;
        let bad = std::str::from_utf8(b).is_err();
        invalid += usize::from(bad);
        assert_eq!(
            status,
            if bad { 1 } else { 7 },
            "utf8 seed={SEED} i={i} {b:?}"
        );
        if i % 100000 == 99999 {
            eprintln!("{} paired inputs", i + 1)
        }
    }
    (hits, invalid, errors, mixed_errors)
}
