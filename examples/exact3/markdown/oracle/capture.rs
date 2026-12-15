// Test-side observers. The reference still runs the original assertions.
use exact_markdown as stock;
use std::io::Write;
type Config = (String, String, bool);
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
    for x in [op, r.start, r.end, spoken as u32] {
        buf.extend(x.to_le_bytes());
    }
    for x in [t.name().unwrap_or("documents"), s, arg, &k, &f, out] {
        buf.extend((x.len() as u32).to_le_bytes());
        buf.extend(x.as_bytes());
    }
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
        t.push((a.spoken(), (k.into(), f.into(), true)));
        t.push((a.clone(), (k.into(), f.into(), false)));
    });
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
    log_case(12, "", Range::default(), "", &a, &o);
    a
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
        pair(&mut o, n.definition.unwrap_or_default());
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
                txt(&mut o, t)
            }
            Segment::Image { caption, src } | Segment::Video { caption, src } => {
                o.push(if matches!(x, Segment::Image { .. }) {
                    'I'
                } else {
                    'V'
                });
                txt(&mut o, caption);
                txt(&mut o, src)
            }
            Segment::Embed { caption, embed } => {
                o.push('E');
                txt(&mut o, caption);
                put_embed(&mut o, embed)
            }
            Segment::Table { rows } => {
                o.push('A');
                for row in rows {
                    for t in row {
                        txt(&mut o, t)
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
                txt(&mut o, lang);
                txt(&mut o, body);
                val(&mut o, *closed as u8)
            }
        }
    }
    log_case(
        5 + split as u32,
        s,
        Range::caret(n as u32),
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
        pair(&mut o, p.source.unwrap_or_default());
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
        log_case(9, s, r, &format!("{n}\0{a}"), &Atoms::default(), &o);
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
    let mut seed = 1045u32;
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
    for j in 0..512 {
        let mut s = String::new();
        for _ in 0..j % 47 {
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
