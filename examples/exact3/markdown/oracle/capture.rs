// Test-side observers. The reference still runs the original assertions.
use exact_markdown as stock;
use std::io::Write;
type Config = (String, String, u32);
thread_local! {static CFG:std::cell::RefCell<Vec<(Atoms,Config)>>=Default::default();}
fn log_case(op: u32, s: &str, r: Range, arg: &str, a: &Atoms, out: &str) {
    let (k, f, spoken) = CFG.with(|v| {
        v.borrow()
            .iter()
            .rev()
            .find(|x| &x.0 == a)
            .map(|x| x.1.clone())
            .unwrap_or_default()
    });
    let mut buf = Vec::new();
    let t = std::thread::current();
    for x in [op, r.start, r.end, spoken] {
        buf.extend(x.to_le_bytes());
    }
    for x in [t.name().unwrap_or("documents"), s, arg, &k, &f, out] {
        buf.extend((u32::try_from(x.len()).unwrap()).to_le_bytes());
        buf.extend(x.as_bytes());
    }
    if SMALL.with(|slot| {
        if let Some(dest) = slot.borrow_mut().as_mut() {
            assert!(dest.is_empty());
            dest.extend_from_slice(&buf);
            true
        } else {
            false
        }
    }) {
        return;
    }
    let alt = if s.len() > 2688 {
        small_case(t.name().unwrap_or("documents"), op, s, r)
    } else {
        vec![]
    };
    buf.extend((u32::try_from(alt.len()).unwrap()).to_le_bytes());
    buf.extend(alt);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("LOG").unwrap())
        .unwrap()
        .write_all(&buf)
        .unwrap();
}
fn val(s: &mut String, n: impl std::fmt::Display) {
    s.push_str(&format!("{n}:"))
}
fn txt(s: &mut String, x: &str) {
    val(s, x.len());
    s.push_str(x)
}
fn pair(s: &mut String, r: Range) {
    val(s, r.start);
    val(s, r.end)
}
fn parse(k: &str, f: &str) -> Atoms {
    let a = Atoms::parse(k, f);
    CFG.with(|v| {
        let mut t = v.borrow_mut();
        t.push((a.spoken(), (k.into(), f.into(), 1)));
        t.push((a.clone(), (k.into(), f.into(), 0)));
    });
    log_config(&a);
    a
}
fn log_config(a: &Atoms) {
    let mut o = String::new();
    for row in &a.kinds {
        txt(&mut o, &row.name);
        val(&mut o, row.role as u32);
        match &row.form {
            AtomForm::Scheme(x) => {
                val(&mut o, 1);
                txt(&mut o, x)
            }
            AtomForm::Relative => {
                val(&mut o, 2);
                txt(&mut o, "relative")
            }
            AtomForm::Prefix(x) => {
                val(&mut o, 3);
                txt(&mut o, &x.iter().collect::<String>())
            }
        }
    }
    o.push(';');
    for (src, row) in &a.faces {
        for x in [
            src,
            &row.label,
            &row.icon,
            &row.title,
            &row.color,
            &row.background_color,
            &row.direction,
            &row.aria_label,
        ] {
            txt(&mut o, x)
        }
    }
    log_case(12, "", Range::default(), "", a, &o);
}
fn style(s: &str, r: Option<Range>) -> Styled {
    style_with(s, r, &Atoms::default())
}
fn style_with(s: &str, r: Option<Range>, a: &Atoms) -> Styled {
    let v = stock::style_with(s, r, a);
    let mut o = stock::wire::styled(&v);
    for p in &v.paragraphs {
        val(&mut o, p.content);
        if let ParagraphKind::Code(lang) = &p.kind {
            txt(&mut o, lang)
        }
    }
    o.push(';');
    for n in &v.footnotes {
        txt(&mut o, &n.label);
        val(&mut o, n.ordinal);
        for x in &n.references {
            pair(&mut o, *x)
        }
        o.push(';');
        if let Some(r) = n.definition {
            pair(&mut o, r);
        } else {
            o.push('-');
        }
    }
    o.push(';');
    for l in &v.links {
        pair(&mut o, l.open);
        pair(&mut o, l.close)
    }
    o.push(';');
    for (l, h) in &v.delimiters {
        pair(&mut o, *l);
        pair(&mut o, *h)
    }
    o.push(';');
    for t in &v.atoms {
        pair(&mut o, t.range);
        val(&mut o, t.kind);
        txt(&mut o, &t.source);
        txt(&mut o, &t.href);
        txt(&mut o, &t.label)
    }
    log_case(1 + r.is_some() as u32, s, r.unwrap_or_default(), "", a, &o);
    v
}
fn plain(s: &str) -> String {
    plain_with(s, &Atoms::default())
}
fn plain_with(s: &str, a: &Atoms) -> String {
    plain_range(s, Range::new(0, u32::MAX), a)
}
fn plain_range(s: &str, r: Range, a: &Atoms) -> String {
    let o = stock::plain_range(s, r, a);
    log_case(3, s, r, "", a, &o);
    o
}
fn put_embed(o: &mut String, e: &Embed) {
    for x in [e.provider.name(), &e.id, &e.url, &e.frame, &e.poster] {
        txt(o, x)
    }
}
fn embed(s: &str) -> Option<Embed> {
    let e = stock::embed(s);
    let mut o = String::new();
    if let Some(v) = &e {
        put_embed(&mut o, v)
    }
    log_case(4, s, Range::default(), "", &Atoms::default(), &o);
    e
}
fn segments(s: &str, n: usize) -> Vec<Segment<'_>> {
    segs(s, n, false)
}
fn segments_with_fences(s: &str, n: usize) -> Vec<Segment<'_>> {
    segs(s, n, true)
}
fn segs(s: &str, n: usize, split: bool) -> Vec<Segment<'_>> {
    let borrow = |o: &mut String, x: &str| {
        val(
            o,
            if x.is_empty() {
                0
            } else {
                x.as_ptr() as usize - s.as_ptr() as usize
            },
        );
        val(o, x.len());
    };
    let v = if split {
        stock::segments_with_fences(s, n)
    } else {
        stock::segments(s, n)
    };
    let mut o = String::new();
    for x in &v {
        match x {
            Segment::Text(t) => {
                o.push('T');
                borrow(&mut o, t)
            }
            Segment::Image { caption, src } | Segment::Video { caption, src } => {
                o.push(if matches!(x, Segment::Image { .. }) {
                    'I'
                } else {
                    'V'
                });
                borrow(&mut o, caption);
                match src {
                    std::borrow::Cow::Borrowed(x) => borrow(&mut o, x),
                    std::borrow::Cow::Owned(x) => {
                        val(&mut o, u32::MAX);
                        txt(&mut o, x)
                    }
                }
            }
            Segment::Embed { caption, embed } => {
                o.push('E');
                borrow(&mut o, caption);
                put_embed(&mut o, embed)
            }
            Segment::Table { rows } => {
                o.push('A');
                for row in rows {
                    for t in row {
                        borrow(&mut o, t)
                    }
                    o.push(';')
                }
                o.push(';')
            }
            Segment::Fence { lang, body, closed }
            | Segment::Widget {
                kind: lang,
                body,
                closed,
            } => {
                o.push(if matches!(x, Segment::Fence { .. }) {
                    'F'
                } else {
                    'W'
                });
                borrow(&mut o, lang);
                borrow(&mut o, body);
                val(&mut o, *closed as u8)
            }
        }
    }
    log_case(
        5 + split as u32,
        s,
        Range::caret(u32::try_from(n).unwrap()),
        "",
        &Atoms::default(),
        &o,
    );
    v
}
fn pieces(s: &str) -> Vec<Piece> {
    pieces_with(s, &Atoms::default())
}
fn pieces_with(s: &str, a: &Atoms) -> Vec<Piece> {
    let v = stock::pieces_with(s, a);
    let mut o = String::new();
    for p in &v {
        txt(&mut o, &p.text);
        for n in [
            p.scale.to_bits(),
            p.weight as u32,
            p.italic as u32,
            p.mono as u32,
            p.strike as u32,
            p.role as u32,
            p.indent.to_bits(),
            p.hang as u32,
        ] {
            val(&mut o, n)
        }
        txt(&mut o, &p.href);
        if let Some(r) = p.source {
            pair(&mut o, r);
        } else {
            o.push('-');
        }
        if let Some(t) = &p.atom {
            val(&mut o, t.role as u32);
            for x in [
                &t.kind,
                &t.icon,
                &t.title,
                &t.href,
                &t.source,
                &t.color,
                &t.background_color,
                &t.direction,
                &t.aria_label,
            ] {
                txt(&mut o, x)
            }
        }
        o.push(';');
    }
    o.push(';');
    o.push_str(&stock::spoken(&v));
    log_case(7, s, Range::default(), "", a, &o);
    v
}
fn selection(s: &str, r: Range) -> Selection {
    wire::selection(s, r);
    stock::selection(s, r)
}
fn edit(s: &str, r: Range, c: Command) -> Edit {
    use Command::*;
    let op = match &c {
        Bold => 1,
        Italic => 2,
        Code => 3,
        Strike => 4,
        Link(_) => 5,
        Heading(_) => 6,
        Bullet => 7,
        Ordered => 8,
        Task => 9,
        Quote => 10,
        CodeBlock => 11,
        Footnote => 12,
        Figure(_) => 13,
        Indent => 14,
        Outdent => 15,
        ToggleTask => 16,
        Newline => 17,
    };
    let a = match &c {
        Link(a) | Figure(a) => a.clone(),
        Heading(n) => n.to_string(),
        _ => String::new(),
    };
    let v = stock::edit(s, r, c);
    let mut o = String::from("{\"replacements\":[");
    for (i, (b, t)) in v.replacements.iter().enumerate() {
        if i > 0 {
            o.push(',')
        }
        o.push_str(&format!("[{},{},", b.start, b.end));
        stock::wire::json_string(&mut o, t);
        o.push(']');
    }
    o.push_str(&format!(
        "],\"selection\":[{},{}]}}",
        v.selection.start, v.selection.end
    ));
    o.push_str(&v.apply(s));
    log_case(20 + op, s, r, &a, &Atoms::default(), &o);
    v
}
mod wire {
    use super::*;
    pub use stock::wire::json_string;
    pub fn selection(s: &str, r: Range) -> String {
        selection_with(s, r, &Atoms::default())
    }
    pub fn selection_with(s: &str, r: Range, a: &Atoms) -> String {
        let o = stock::wire::selection_with(s, r, a);
        log_case(8, s, r, "", a, &o);
        o
    }
    pub fn edit(s: &str, r: Range, n: &str, a: &str) -> String {
        let o = stock::wire::edit(s, r, n, a);
        log_case(
            9,
            s,
            r,
            &format!("{}:{n}{a}", n.len()),
            &Atoms::default(),
            &o,
        );
        o
    }
}
fn reply_runs(s: &str) -> Option<Vec<ReplyRun>> {
    let v = stock::reply_runs(s);
    let mut o = String::new();
    if let Some(r) = &v {
        for t in r {
            txt(&mut o, &t.text);
            val(&mut o, t.strong as u8);
            val(&mut o, t.code as u8)
        }
    }
    log_case(10, s, Range::default(), "", &Atoms::default(), &o);
    v
}
#[test]
fn seeded_boundaries() {
    for (mut seed, count, limit) in [(1045u32, 512, 47), (777u32, 8192, 91)] {
        let alphabet = [
            "[",
            "]",
            "_",
            ">",
            "<",
            "(",
            ")",
            "!",
            "*",
            "\n",
            "\\",
            "🐚",
            "\x60",
            " ",
            "\r",
            "^",
            "-",
            ":",
            "~",
            "é",
            "@",
            "a",
            "1",
            "\t",
            "#",
            ".",
            "https://a.b",
            "**b**",
            "[a](v)",
        ];
        for j in 0..count {
            let mut s = String::new();
            for _ in 0..j % limit {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                s.push_str(alphabet[seed as usize % alphabet.len()]);
            }
            let r = Range::new(seed % 21, (seed >> 16) % 37);
            style(&s, None);
            style(&s, Some(r));
            plain(&s);
            segments(&s, 16);
            pieces(&s);
            selection(&s, r);
            reply_runs(&s);
            let names = [
                "bold",
                "italic",
                "code",
                "strike",
                "link",
                "heading",
                "bullet",
                "ordered",
                "task",
                "quote",
                "codeblock",
                "footnote",
                "figure",
                "indent",
                "outdent",
                "toggleTask",
                "newline",
                "other",
            ];
            wire::edit(
                &s,
                r,
                names[j % names.len()],
                if j % 2 == 0 { "a b<)" } else { "2" },
            );
        }
    }
}
fn video(s: &str) -> bool {
    let ok = stock::video(s);
    log_case(
        0,
        s,
        Range::default(),
        "",
        &Atoms::default(),
        if ok { "1" } else { "0" },
    );
    ok
}
#[test]
fn value_boundaries() {
    let a = Atoms::default();
    let r = Range::new(1, 5);
    for s in [
        "",
        "\0\"\\\t\r\n🐚",
        "[λ](t)",
        "*hi*",
        "## [a](u)\n\n- [x] x",
    ] {
        let mut o = String::new();
        stock::wire::json_string(&mut o, s);
        log_case(11, s, r, "", &a, &o);
        log_case(13, s, r, "", &a, &stock::wire::style(s, None));
        log_case(14, s, r, "", &a, &stock::wire::style(s, Some(r)));
        let f = stock::selection(s, r);
        let mut facts = String::new();
        txt(&mut facts, &f.formats);
        val(&mut facts, f.mixed as u8);
        txt(&mut facts, &f.link);
        txt(&mut facts, &f.unavailable);
        log_case(15, s, r, "", &a, &facts);
        let e = stock::edit(s, r, Command::Bold);
        let mut arg = String::new();
        for (pos, t) in &e.replacements {
            pair(&mut arg, *pos);
            txt(&mut arg, t)
        }
        log_case(19, s, r, &arg, &a, &e.apply(s));
    }
    for x in [
        "a.MP4",
        "a.mov",
        "aa.M4V?f=2",
        "a.webm",
        ".gif",
        "a.b#x.mp4",
    ] {
        video(x);
    }
    for arg in ["1", "0", "+03", "0006", "7", "-1", " 3", ""] {
        let s = match stock::wire::command("heading", arg) {
            Some(Command::Heading(n)) => format!("6:{n}:"),
            None => "0:0:".into(),
            _ => unreachable!(),
        };
        log_case(17, "heading", r, arg, &a, &s);
    }
    let mut v = Styled::default();
    v.paragraphs.push(Paragraph {
        range: r,
        kind: ParagraphKind::Heading(3),
        content: 0,
        depth: 2,
        quote: 1,
    });
    v.spans.push(Span {
        range: r,
        style: 16,
        href: "a\"b".into(),
    });
    v.hidden.push(r);
    v.replaced.push(Replaced {
        range: r,
        with: Replacement::Footnote("3".into()),
    });
    log_case(
        18,
        "",
        r,
        "1:1:5:1:3:2:1:1:1:5:16:3:a\"b1:1:5:1:1:5:4:1:3",
        &a,
        &stock::wire::styled(&v),
    );
    let x = parse(
        r#"[{"name":"citation","link":"cite:"},{"name":"mention","prefix":"@"}]"#,
        r#"[{"source":"@q","label":"\ud83c\udf89","ariaLabel":"party"}]"#,
    );
    let s = "[x](cite:1) @q ";
    plain_range(s, Range::caret(13), &x);
    let pieces = stock::pieces_with(s, &x);
    let mut arg = String::new();
    for p in &pieces {
        txt(&mut arg, &p.text);
        txt(&mut arg, p.atom.as_ref().map_or("", |t| &t.aria_label))
    }
    log_case(20, "", r, &arg, &a, &stock::spoken(&pieces));
    for sel in [Range::new(0, 11), Range::new(12, 14), Range::new(0, 15)] {
        wire::selection_with(s, sel, &x);
    }
    for k in [
        "[{}]",
        r#"[{"name":"x","prefix":"\ud800"}]"#,
        r#"[{"name":"x","prefix":"\u00e9","extra":[{}]}]"#,
        r#"[{"name":"x","prefix":"@"},]"#,
    ] {
        parse(k, "[]");
    }
}

#[test]
fn segment_borrows() {
    for s in [
        "aaa\n\n~~~widget json\naaa\n~~~\n\naaa",
        "![aaa](aaa)\n\n![aaa](<a\\(b\\)>)\n\n![aaa](aaa)",
        "| a | a |\n|---|---|\n| a | a |",
    ] {
        segments(s, 1);
        segments_with_fences(s, 0);
    }
}

#[test]
fn literal_command_inputs() {
    for n in ["bold\0link", "link", "heading", "toggleTask", "outdent"] {
        wire::edit("  - [ ] a", Range::new(8, 9), n, "a\0b");
    }
}

#[test]
fn value_projections() {
    let empty = Atoms::default();
    for &(start, end) in &[(0, 0), (u32::MAX, 0), (1, u32::MAX), (7, 3)] {
        let r = Range::new(start, end);
        for (tag, v) in [(40, r), (41, Range::caret(start))] {
            let pair = ((v.start as u64) << 32) | v.end as u64;
            log_case(tag, "", r, "", &empty, &pair.to_string());
        }
    }
    let config = parse(
        r#"[{"name":"pill","prefix":"@"}]"#,
        r#"[{"source":"@z"},{"source":"@a","label":"A"}]"#,
    );
    for a in [&empty, &config] {
        log_case(
            42,
            "",
            Range::caret(u32::try_from(a.kinds.len()).unwrap()),
            "",
            &empty,
            &(a.is_empty() as u8).to_string(),
        );
        for src in ["", "@a", "@z", "absent"] {
            let pos = a.face(src).map_or(0, |v| {
                a.faces.values().position(|x| std::ptr::eq(v, x)).unwrap() + 1
            });
            log_case(38, src, Range::default(), "", a, &pos.to_string());
        }
    }
    for p in [
        Provider::YouTube,
        Provider::X,
        Provider::Instagram,
        Provider::TikTok,
    ] {
        let mut v = String::new();
        txt(&mut v, p.name());
        log_case(39, "", Range::caret(p as u32 + 1), "", &empty, &v);
    }
}
