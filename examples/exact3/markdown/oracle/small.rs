// The largest fixed byte region admits 2,688 source bytes. Only retain
// a second, Rust-evaluated request for inputs which exceed that limit.
thread_local! {
    static SMALL: std::cell::RefCell<Option<Vec<u8>>> = const {std::cell::RefCell::new(None)};
}

fn stress_witness(s: &str) -> String {
    if s.starts_with("[^unused]:") {
        return "[^unused]: unused\n\n[^f0]: first\n\n[^f1] [^f0] [^f0]\n\n[^last]: unused last"
            .into();
    }
    // Collapse each long periodic run independently. Keep the nesting
    // threshold crossed, including the matching side of nested labels.
    let mut out = String::new();
    let mut rest = s;
    let nesting = s.contains("](u)")
        || s.contains("](v)")
        || s.contains("](w)")
        || s.contains("[^a[^a")
        || s.contains("([a](")
        || s.contains("( [a](")
        || s.contains("(x [a](")
        || s.starts_with("[[[");
    while !rest.is_empty() {
        let mut found = false;
        for m in 1..=128.min(rest.len() / 4) {
            let Some(unit) = rest.get(..m) else { continue };
            if !rest[m..].starts_with(unit) {
                continue;
            }
            let count = rest
                .as_bytes()
                .chunks_exact(m)
                .take_while(|x| *x == unit.as_bytes())
                .count();
            if count < 4 {
                continue;
            }
            let limit = if nesting { 33 } else { 2 };
            out.push_str(&unit.repeat(count.min(limit)));
            rest = &rest[count * m..];
            found = true;
            break;
        }
        if !found {
            let c = rest.chars().next().unwrap();
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    assert!(out.len() <= 2688, "unhandled stress input {}", out.len());
    out
}

fn document_witness(s: &str, op: u32, r: Range) -> (String, Range) {
    if matches!(op, 1 | 3 | 5) {
        // Retain each distinct block family in the reader/segment pass.
        // Use minimal syntax, including an example of each inline flag.
        use stock::ParagraphKind::*;
        let v = stock::style(s, None);
        let mut parts = vec![];
        for p in &v.paragraphs {
            let x = match p.kind {
                Body => "a",
                Heading(_) => "# h",
                Bullet => "- b",
                Ordered => "1. o",
                Task(false) => "- [ ] t",
                Task(true) => "- [x] t",
                Fence | Code(_) => "~~~\nx\n~~~",
                Rule => "---",
                Footnote => "[^a]: n",
                Table => "a|b\n---|---\nx|y",
                Embed => "https://youtu.be/dQw4w9WgXcQ",
                Image => "![a](b)",
                Video => "![a](b.mp4)",
            };
            if !parts.contains(&x) {
                parts.push(x)
            }
            if p.quote != 0 && !parts.contains(&"> q") {
                parts.push("> q")
            }
        }
        let mask = v.spans.iter().fold(0, |m, p| m | p.style);
        for (bit, x) in [
            (BOLD, "**b**"),
            (ITALIC, "*i*"),
            (CODE, "\x60c\x60"),
            (STRIKE, "~~s~~"),
            (LINK, "[x](u)"),
            (IMAGE, "i ![x](u)"),
        ] {
            if mask & bit != 0 {
                parts.push(x)
            }
        }
        if !v.footnotes.is_empty() {
            parts.push("[^a]")
        }
        let text = parts.join("\n\n");
        let sel = if op == 5 && r.start != 0 && s.len() > r.start as usize {
            Range::caret((u32::try_from(text.len()).unwrap() / 2).max(1))
        } else {
            r
        };
        return (text, sel);
    }
    // Edits and subsequent reveal requests retain the actual selected line
    // and its UTF-16 caret. Retain a fence around code and local syntax.
    let mut units = 0;
    let mut at = s.len();
    for (i, c) in s.char_indices() {
        if units >= r.start {
            at = i;
            break;
        }
        units += u32::try_from(c.len_utf16()).unwrap();
    }
    let lo = s[..at].rfind('\n').map_or(0, |x| x + 1);
    let hi = s[at..].find('\n').map_or(s.len(), |x| x + at);
    let start = s[lo..at]
        .char_indices()
        .rev()
        .nth(47)
        .map_or(lo, |(i, _)| lo + i);
    let end = s[at..hi].char_indices().nth(48).map_or(hi, |(i, _)| at + i);
    let fenced = stock::style(s, None).paragraphs.iter().any(|p| {
        p.range.start <= r.start
            && r.start <= p.range.end
            && matches!(p.kind, ParagraphKind::Code(_))
    });
    let prefix = if fenced {
        "~~~\n"
    } else if lo > 0 {
        "p\n"
    } else {
        ""
    };
    let suffix = if fenced {
        "\n~~~"
    } else if hi < s.len() {
        "\nn"
    } else {
        ""
    };
    let a = u32::try_from(prefix.len() + s[start..at].encode_utf16().count()).unwrap();
    let b = a + r
        .end
        .saturating_sub(r.start)
        .min(u32::try_from(s[at..end].encode_utf16().count()).unwrap());
    (
        format!("{prefix}{}{suffix}", &s[start..end]),
        Range::new(a, b),
    )
}

fn small_case(name: &str, op: u32, s: &str, r: Range) -> Vec<u8> {
    let (short, range) = if name == "documents" {
        document_witness(s, op, r)
    } else {
        (stress_witness(s), r)
    };
    assert!(short.len() <= 2688);
    SMALL.with(|cell| *cell.borrow_mut() = Some(Vec::new()));
    match op {
        1 | 2 => {
            style(&short, (op == 2).then_some(range));
        }
        3 => {
            plain(&short);
        }
        5 => {
            segments(&short, range.start as usize);
        }
        7 => {
            pieces(&short);
        }
        _ => {
            let command = match op {
                21 => Command::Bold,
                27 => Command::Bullet,
                30 => Command::Quote,
                31 => Command::CodeBlock,
                32 => Command::Footnote,
                37 => Command::Newline,
                _ => panic!("no reduction for {op} in {name}"),
            };
            edit(&short, range, command);
        }
    }
    SMALL.with(|cell| cell.take().unwrap())
}
