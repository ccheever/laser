// Fixed seed. Every comparison uses a distinct parser input including its origin.
// Lexical errors never count as visits to a token-consuming production.
use std::sync::atomic::Ordering::Relaxed;
use trial::parser::probes::{self, SKIP};
const SEED: u64 = 0x5ca1_e119_6000_f00d;
fn next(s: &mut u64) -> u32 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*s >> 32).try_into().unwrap()
}
fn sample(mode: &str, i: u32, r: u32) -> String {
    let id = if i % 65536 == 0 {
        "x".repeat(4096)
    } else {
        format!("x{i}")
    };
    let mut bits = r;
    macro_rules! pick {($($x:expr),+)=>{{
        let choices=[$($x),+];
        bits=bits.rotate_left(7);
        choices[bits as usize%choices.len()]
    }}}
    let lit = pick!(
        "true",
        "none",
        "?",
        "0",
        "\"\"",
        "\"é\n💡\"",
        "-1.25",
        "a?.b",
        "x.trim()",
        "[1, /- ?, 3]",
        "`${x}`",
        "` `",
        "`${}`",
        "`${`a${x}`}`",
        "`${x y}`",
        "``",
        "\"a\u{1}b\"",
        "a === b",
        "f(1,2)",
        "x ?? y",
        "x ?? 50%",
        "a || b && c",
        "x ?? y || z",
        "[50%]",
        "-!x /- y",
        "`$`",
        "`${x}$`",
        "a ?? b or c",
        "a ? b\n  : c"
    );
    let op = pick!(
        "+", "%", "??", "===", "!=", "*", "&&", "||", "and", "or", "is", "/"
    );
    let ty = pick!(
        "T",
        "number",
        "string?",
        "action(T)",
        "Id<User>",
        "T??",
        "option<X>",
        "?"
    );
    let rest = format!(" {id}");
    let end = pick!("", "\n", ";", "\n\n", &rest, ":", " {", " = 0");
    let expression = || match r % 30 {
        0 => format!("({id} {op} {lit})"),
        1 => format!("f({id}, {lit})"),
        2 => format!("[{lit}, /- {id}]"),
        3 => format!("{id}.map(x => {lit})"),
        4 => format!("{id} ? {lit} : 0"),
        5 => format!("match {id} {{ case E.X(a) => {lit}, case _ => 0 }}"),
        6 => format!("`hello ${{{id}}}${{{lit}}}`"),
        7 => format!("{id} with {{ a: {lit} }}"),
        8 => format!("{id}?.x ?? {lit}"),
        9 => format!("{i} %"),
        10 => format!("{i}%"),
        11 => format!("{id} ? {lit} : -{i}% web.x=1"),
        12 => format!("{id} ? 1 : {i} % a=1"),
        13 => format!("`${{? {i}}}`"),
        14 => format!("`${{`${{length({id})}}${{1 2}}`}}`"),
        15 => format!("{id} ?? -{i}% web.x=1"),
        16 => format!("{id} ?? {lit} || {i}"),
        17 => format!("{id} || {i} && {lit}"),
        18 => format!("f({id}, [{i}%], 2)"),
        19 => format!("!{id} /- {lit}"),
        20 => format!("-{id}.{id} /- {lit}"),
        21 => format!("`${{{id} ?? {i}%}}`"),
        22 => format!("{id} {op} {lit} {op} {i}"),
        23 => format!("{id} ?? {i} or {lit}"),
        24 => format!("{id} ? {i}\n  : {lit}"),
        25 => format!("`{id}$`"),
        26 => format!("`${{{id}}}$`"),
        27 => format!("`{id}${{{i}}}$x`"),
        28 => format!("{i}%;"),
        _ => lit.into(),
    };
    match mode {
        "expr" | "built" | "record_expression" | "wrap_for_empty" | "format_unit_number" => {
            format!("{}{end}", expression())
        }
        "parse_match_pattern" | "is_enum_match_ahead" => format!(
            "{}{id}{}",
            pick!(
                "E.A(",
                "V(",
                "\"s\" | \"",
                "case A(",
                "/- case V(",
                "_ ",
                "",
                "{ case X("
            ),
            pick!(")", ",_)", "\"", ",x)", ",", end)
        ),
        "id_type" => format!(
            "Id<U{i}{}",
            pick!("> ", ",number>", ",string>", ",bool>", ",", "", ">?")
        ),
        "parse_duration_expr" => {
            if r % 3 == 0 {
                format!("{}{end}", expression())
            } else {
                format!("{i}.5{}{end}", pick!("s", "ms", "%", "px", "deg", ""))
            }
        }
        "arrow" | "arrow_ahead" | "arrow_params" => format!(
            "{}{} {lit}{end}",
            if r % 2 == 0 { format!("({id},y)") } else { id },
            pick!(" =>", "=>", ",", "=", " =>", "")
        ),
        "at_slashdash" | "skip_slashdash_node" => format!(
            "{}{}{end}",
            if mode == "at_slashdash" && r % 2 == 0 {
                ""
            } else {
                "/- "
            },
            pick!(
                "empty",
                "?",
                "text \"ok\"",
                "button()",
                "@foo",
                "button(x)",
                ""
            )
        ),
        "eat_block_colon" | "eat_block_colon_newline" => format!(
            "{}{end}",
            pick!(":", ":\n", ": ", ": x", "x", "=", "if", "(")
        ),
        "apply_physical_unit" => format!(
            "{i}{}{end}",
            pick!(
                "%", "%2", " %", " % 2", "% -1", "% + x", "x", " px", "rem", "ms", ""
            )
        ),
        "canonical_html_tag" | "finalize_element" => id,
        "slate_type_decl" => format!(
            "type C{i} = {{ {id}: {ty}{}{}",
            pick!("", ",", "; /- z: T", ", y:X", ", x: X", " z: Z"),
            pick!("}", " }", "", end)
        ),
        "slate_enum_eq_decl" | "is_slate_enum_eq_ahead" => format!(
            "enum X{i} = {}{}",
            pick!(
                "A | B",
                "| A | B(a:T)",
                "bad",
                "\n  /- | A\n  | B",
                "A | A",
                "A(",
                ""
            ),
            end
        ),
        "eat_tag_hash_id" => format!("tag{i}{}{end}", pick!("#item", "#when", "", " name", "#a")),
        "parse_slate_style_when" => format!(
            "when {}{}{}",
            pick!(
                "env.reducedMotion",
                "theme.bad",
                "env.bad",
                "env",
                "env.reducedMotion"
            ),
            pick!(":", " {", ":\n  color: red\n", ":\n  opacity: 1\n", ""),
            end
        ),
        "apply_optional_suffix" => format!(
            "U{i}{}{end}",
            pick!("?", "??", "? ?", " ?", "???", "", "? ? ?")
        ),
        "parse_optional_refinement" => format!(
            "{}{}{end}",
            pick!("where ", "where -", "", "where "),
            pick!(
                "!isEmpty", "!bad", "0 .. 1", "1 .. -2", "1 ..", "1 .. 1", lit, &id
            )
        ),
        "parse_enum_vocab" => format!(
            "= {}\"{id}\"{}{end}",
            pick!("*", "", ""),
            pick!(
                "",
                " | *\"a\"",
                " | \"\"",
                " |",
                " | bad",
                " | \"a\" | \"a\""
            )
        ),
        "parse_action_type" | "parse_component_inline_params" => format!(
            "({}{}{ty}{}{end}",
            pick!("", "@", "/- "),
            pick!("x:", "", "x?:", "x="),
            pick!(")", ",)", ", y:U)", "", ",x:T)")
        ),
        "parse_directional_member" => match r % 6 {
            0 => format!("in-out {id}"),
            1 => format!("out {id}"),
            2 | 3 => format!(
                "in {id}: {ty}{}{end}",
                if r % 2 == 0 {
                    format!(" = {lit}")
                } else {
                    String::new()
                }
            ),
            _ => format!("event {id}({ty},x:T){end}"),
        },
        "parse_paren_element_args" | "parse_component_call_args" => format!(
            "{}{}{}{end}",
            if mode == "parse_paren_element_args" {
                "("
            } else {
                ""
            },
            pick!("", "/- ", "x, ", "name = ", "a = 1, ", "style = "),
            pick!(
                "a)",
                "style)",
                "style=s, style)",
                "style=\"a\", style)",
                "style, style=s)",
                "style, style)",
                "document)",
                "switch)",
                "multiple)",
                "autofocus)",
                "a, a)",
                "x=1)",
                "style=\"x\")",
                "",
                &id,
                ")",
                lit
            )
        ),
        "node_hole" => format!("?{end}"),
        "node_empty" => format!("empty{end}"),
        "view_rest_let" | "parse_view_let_header" => format!("let {id} = {lit}{end}"),
        "node_section" => format!(
            "@{}{}{end}",
            pick!("if", "when", "header", &id),
            pick!(":", ":\n  empty\n", " {", "")
        ),
        "node_with_style" => format!(
            "with style({}){}{end}",
            pick!("", &id, "a,b", "x=1"),
            pick!(":", ":\n  empty\n", " {", "")
        ),
        _ => panic!("{mode}"),
    }
}
fn bytes(n: u32) {
    let mut s = SEED;
    let mut seen = [false; 256];
    for i in 0..n {
        let r = next(&mut s).to_le_bytes();
        let byte = i.to_le_bytes()[0];
        let input = [b'"', r[0] & 127, byte, r[1], r[2], r[3], b'"'];
        seen[byte as usize] = true;
        let result = syntax_ffi::cs_lex(
            &input,
            1,
            1,
            i,
            1,
            &mut [0; 96],
            &mut [0; 200],
            &mut [0; 192],
            &mut [0; 512],
            &mut [0; 16],
        )
        .unwrap();
        let at = std::str::from_utf8(&input).err().map(|e| e.valid_up_to());
        assert_eq!(
            (result.status == 1).then_some(result.progress as usize),
            at,
            "bytes {i} {input:?}"
        );
    }
    assert!(seen.iter().all(|x| *x));
    println!("bytes {n}");
}
fn main() {
    let n = std::env::args()
        .nth(1)
        .map(|s| s.parse().unwrap())
        .unwrap_or(1_000_000);
    let list = std::fs::read_to_string("entries").unwrap();
    let shard = std::env::args().nth(2);
    for (index, mode) in list.lines().enumerate() {
        if shard.is_none() || shard.as_ref().unwrap().parse::<usize>().unwrap() == index % 2 {
            compare(mode, n);
        }
    }
    if shard.as_deref() != Some("1") {
        bytes(n)
    }
}
fn compare(mode: &str, n: u32) {
    let mut s = SEED;
    let mut detected = false;
    let mut i = 0;
    while i < n {
        let r = next(&mut s);
        let input = sample(mode, i, r);
        let Some(expected) = capture::parser::probes::run(mode, &input, i, r) else {
            continue;
        };
        probes::reset();
        let actual = trial::parser::probes::run(mode, &input, i, r).unwrap();
        assert!(
            probes::visited(),
            "{mode} {i} {r} {input:?} bypassed K in {:?}",
            probes::missed()
        );
        assert_eq!(expected, actual, "{mode} {i} {r} {input:?}");
        if !detected {
            probes::reset();
            SKIP.store(true, Relaxed);
            let skipped = trial::parser::probes::run(mode, &input, i, r).unwrap();
            SKIP.store(false, Relaxed);
            assert!(!probes::visited() && probes::missed() == Some(mode));
            detected = expected != skipped;
        }
        i += 1;
    }
    assert!(detected, "missed early return in {mode}");
    println!("checked {mode} {i} skip-detected");
}
