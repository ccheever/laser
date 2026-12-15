// Exercise public parse error selection alongside private parser state.
use std::sync::atomic::Ordering::Relaxed;
use trial::parser::probes;

fn check_header_guard() {
    // Stock Rust can answer this production while calling K for its child.
    // The returned value is correct in both cases. The route must differ.
    for mode in ["parse_view_let_header", "view_rest_let"] {
        let input = "let v = x + 1\n";
        let expected = capture::parser::probes::run(mode, input, 1, 0).unwrap();
        assert!(expected.starts_with("Ok("));
        for bypass in [false, true] {
            probes::reset();
            probes::RUST_HEADER.store(bypass, Relaxed);
            let actual = probes::run(mode, input, 1, 0).unwrap();
            probes::RUST_HEADER.store(false, Relaxed);
            assert_eq!(expected, actual);
            assert_eq!(probes::visited(), !bypass);
            assert_eq!(probes::missed(), bypass.then_some("parse_view_let_header"));
        }
        println!("Rust header bypass detected in {mode}");
    }
}

fn main() {
    check_header_guard();
    let mut total = 0;
    let mut failed = 0;
    for line in include_str!("audit.txt").lines() {
        let mut fields = line.splitn(3, ' ');
        let mode = fields.next().unwrap();
        let seed = fields.next().unwrap().parse().unwrap();
        let input = fields.next().unwrap().replace("\\n", "\n");
        probes::reset();
        let (expected, actual) = if mode == "parse" {
            (
                format!("{:?}", capture::parse(&input)),
                format!("{:?}", trial::parse(&input)),
            )
        } else {
            (
                capture::parser::probes::run(mode, &input, 1, seed).unwrap(),
                trial::parser::probes::run(mode, &input, 1, seed).unwrap(),
            )
        };
        assert!(probes::visited(), "{line} missed {:?}", probes::missed());
        total += 1;
        if expected != actual {
            eprintln!("mismatch {line}\nRust {expected}\nK {actual}");
            failed += 1;
        }
    }
    assert_eq!(failed, 0, "{failed} of {total} regressions differed");
    println!("{total} audit comparisons");
    mixed(
        std::env::args()
            .nth(1)
            .map(|s| s.parse().unwrap())
            .unwrap_or(1_200_000),
    );
}

// Compose fragments with their surrounding syntax. A lone percent can be
// either the start of a unit suffix or a modulo operator. A trailing token
// can fail after different subsets of a subparser's effects have committed.
fn mixed(n: u32) {
    let mut state = 0x1028_a51c_7701_4421_u64;
    let mut pick = |limit: u32| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        u32::try_from(state >> 32).unwrap() % limit
    };
    let mut i = 0;
    let mut refused = 0;
    while i < n {
        let flags = pick(2560);
        let id = format!("x{i}");
        let mut value = if pick(2) == 0 {
            let prefix = ["", "-", "- -"][pick(3) as usize];
            let space = ["", " ", "  "][pick(3) as usize];
            let tail = [
                "", " a=1", " web.x=1", " web.x", " 3", " -1", " +2", ",", ";", "%", " /- x", "}",
            ][pick(12) as usize];
            let mut arm = format!("{prefix}{}{space}%{tail}", pick(1000));
            for _ in 0..pick(4) {
                arm = match pick(5) {
                    0 => format!("{id} ?? {arm}"),
                    1 => format!("{id} ?? y || {arm}"),
                    2 => format!("{id} || y && {arm}"),
                    _ => format!("{id} ? {} : {arm}", pick(50)),
                };
            }
            arm
        } else {
            let part = [
                "?",
                "length(x)",
                "x.trim()",
                "[?,length(x)]",
                "match x { case some(v) => v, case none => 0 }",
                "match x { case A => 1, else => 2 }",
                "`${?}`",
                "x?.y",
                "a ?? b",
            ][pick(9) as usize];
            let trailing = ["", " 1", " x", " +", " )", " 1 2"][pick(6) as usize];
            let mut nested = format!("{part}{trailing}");
            for _ in 0..1 + pick(4) {
                let prior =
                    ["", "${?}", "${length(x)}", "${a.trim()}", "${x?.y}", "é\n"][pick(6) as usize];
                let after = ["", "${?}", "${1 2}", "${length(y)}"][pick(4) as usize];
                nested = format!("`{prior}${{{nested}}}{after}`");
            }
            nested
        };
        match pick(10) {
            0 => value = format!("({value})"),
            1 => value = format!("[/- {value}, ?]"),
            2 => value = format!("match {id} {{ case A => {value}, case _ => 0 }}"),
            3 => value = format!("match {id}:\n  A: {value}\n  _: 0"),
            4 => value = format!("f({value}, {id})"),
            5 => value = format!("[{value}]"),
            6 => value = format!("-!{id} /- {value}"),
            7 => value = format!("`${{{value}}}`"),
            _ => {}
        }
        let (mode, input) = match pick(6) {
            0 => ("parse_view_let_header", format!("let {id} = {value}\n")),
            1 => (
                "parse_paren_element_args",
                format!("(width={value}, height=2)"),
            ),
            2 => (
                "parse_paren_element_args",
                format!("(style={value}, style)"),
            ),
            _ => ("expr", value),
        };
        let Some(expected) = capture::parser::probes::run(mode, &input, i, flags) else {
            continue;
        };
        probes::reset();
        let actual = trial::parser::probes::run(mode, &input, i, flags).unwrap();
        assert!(
            probes::visited(),
            "{mode} {i} {flags} {input:?} bypassed K in {:?}",
            probes::missed()
        );
        assert_eq!(expected, actual, "{mode} {i} {flags} {input:?}");
        if expected.starts_with("Err(") {
            refused += 1;
        }
        i += 1;
    }
    assert!(refused > 0 && refused < i);
    println!("{i} mixed inputs, {refused} refusals");
}
