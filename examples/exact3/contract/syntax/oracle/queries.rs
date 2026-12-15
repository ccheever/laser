use contract_syntax::{HOST_COMMANDS, Span, grammar_table as gt, typed_event};
fn literal(text: &str) -> String {
    let mut res = String::from("b\"");
    for b in text.bytes() {
        res.push_str(&format!("\\x{b:02x}"));
    }
    res.push('"');
    res
}
fn main() {
    let tables = [
        gt::KEYWORDS,
        gt::TOP_LEVEL_KEYWORDS,
        gt::KNOWN_UNITS,
        gt::OPERATORS,
        gt::CONTINUATION_OPERATORS,
        gt::STATE_PSEUDOS,
        gt::PART_PSEUDOS,
        HOST_COMMANDS,
    ];
    println!("pub fn test_cs_vocabulary() -> bool:\n  var dst: FixedArray[u8, 1024]=fixed_new()");
    for (i, t) in tables.into_iter().enumerate() {
        let joined = t.join("\0") + "\0";
        println!(
            "  if cs_grammar_table(id: {i}, edit dst: dst.as_mut_slice())!={}: return false",
            joined.len()
        );
        println!(
            "  if not cs_matches(data: dst.as_slice(), pos: 0, word: {}): return false",
            literal(&joined)
        );
    }
    println!(
        "  return true\npub fn test_cs_events() -> bool:\n  var dst: FixedArray[u8, 32]=fixed_new()"
    );
    for event in ["selectionchange", "navigate", "click", ""] {
        for control in [
            None,
            Some("iframe"),
            Some("field"),
            Some("markdown"),
            Some("input"),
        ] {
            let expected = typed_event(event, control);
            println!(
                "  if cs_typed_event(event: {}, control: {}, edit dst: dst.as_mut_slice())!={}: return false",
                literal(event),
                literal(control.unwrap_or("")),
                expected.len()
            );
            println!(
                "  if not cs_matches(data: dst.as_slice(), pos: 0, word: {}): return false",
                literal(expected)
            );
        }
    }
    println!(
        "  return true\npub fn test_cs_spans() -> bool:\n  var dst: FixedArray[u8, 128]=fixed_new()"
    );
    for (i, s) in [
        Span::point(1, 1),
        Span::at(0, 0, 0, 0),
        Span::at(u32::MAX, 1234567, u32::MAX, 99),
    ]
    .into_iter()
    .enumerate()
    {
        println!(
            "  let span{i}=cs_span_at(line: {}, col: {}, end_col: {}, source_id: {})",
            s.line, s.col, s.end_col, s.source_id
        );
        for (f, expected) in [("fmt", s.to_string()), ("debug_fmt", format!("{s:?}"))] {
            println!(
                "  if cs_span_{f}(span: span{i}, edit dst: dst.as_mut_slice())!={}: return false",
                expected.len()
            );
            println!(
                "  if not cs_matches(data: dst.as_slice(), pos: 0, word: {}): return false",
                literal(&expected)
            );
        }
    }
    println!("  return true");
}
