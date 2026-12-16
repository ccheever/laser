// Data conversion only. No scanner, fallback parser or editor in this crate.
mod k {
    include!(concat!(env!("D"), "/k/md.rs"));
}
use std::{borrow::Cow, collections::BTreeMap};
enum Reply {
    Small(Vec<u32>),
    Large(String),
}
fn dispatch(op: u32, s: &str, r: Range, arg: &str, kinds: &str, faces: &str, mode: u32) -> Reply {
    let Some(mut words) = initial_words([s.len(), arg.len(), kinds.len(), faces.len()]) else {
        return wide(op, r, mode, s, arg, kinds, faces);
    };
    loop {
        let mut w = vec![0; words as usize];
        let st = k::md_request(
            op,
            r.start,
            r.end,
            s.as_bytes(),
            arg.as_bytes(),
            kinds.as_bytes(),
            faces.as_bytes(),
            mode,
            &mut w,
        )
        .unwrap();
        match st {
            0 => {
                static FIRST: std::sync::Once = std::sync::Once::new();
                FIRST.call_once(|| {
                    if let Some(path) = std::env::var_os("MD_RUNTIME_PROBE") {
                        std::fs::write(path, op.to_string()).unwrap();
                    }
                });
                return Reply::Small(w);
            }
            1 => {
                words = pg::pg_retry(words, w[0]).unwrap();
                if words == 0 {
                    drop(w);
                    return wide(op, r, mode, s, arg, kinds, faces);
                }
            }
            _ => panic!("md request {op} status {st}"),
        }
    }
}
fn word(w: &[u32], i: usize) -> usize {
    w[i] as usize
}
fn output(reply: Reply) -> String {
    let w = match reply {
        Reply::Small(w) => w,
        Reply::Large(text) => return text,
    };
    let out = w[word(&w, 2)..word(&w, 0)]
        .iter()
        .map(|&c| u8::try_from(c).unwrap())
        .collect();
    String::from_utf8(out).unwrap()
}
fn call(op: u32, s: &str, r: Range, arg: &str) -> String {
    output(dispatch(op, s, r, arg, "", "", 0))
}
fn configured(op: u32, s: &str, r: Range, a: &Atoms) -> String {
    let (k, f) = a.fields();
    output(dispatch(op, s, r, "", &k, &f, 2))
}
impl Range {
    pub fn new(start: u32, end: u32) -> Self {
        Self::from_pair(k::md_range(start, end).unwrap())
    }
    pub fn caret(at: u32) -> Self {
        Self::from_pair(k::md_caret(at).unwrap())
    }
    fn from_pair(pair: u64) -> Self {
        Self {
            start: u32::try_from(pair >> 32).unwrap(),
            end: u32::try_from(pair & u64::from(u32::MAX)).unwrap(),
        }
    }
}
fn decimal(v: &mut String, n: u64, colon: bool) {
    let mut buf = [0u8; 21];
    let size = pg::pg_number(n, colon as u32, &mut buf).unwrap();
    v.push_str(std::str::from_utf8(&buf[..size as usize]).unwrap());
}
fn digits(n: u32) -> String {
    let mut out = String::new();
    decimal(&mut out, n.into(), false);
    out
}
fn num(v: &mut String, n: impl TryInto<u64>) {
    decimal(v, n.try_into().ok().unwrap(), true)
}
fn txt(v: &mut String, s: &str) {
    num(v, s.len());
    v.push_str(s)
}
fn pair(v: &mut String, r: Range) {
    num(v, r.start);
    num(v, r.end)
}
struct Read<'a>(&'a str);
impl<'a> Read<'a> {
    fn eat(&mut self, x: &str) -> bool {
        if let Some(rest) = self.0.strip_prefix(x) {
            self.0 = rest;
            true
        } else {
            false
        }
    }
    fn tag(&mut self, x: &str) {
        assert!(
            self.eat(x),
            "expected {x} in {:?}",
            self.0.chars().take(60).collect::<String>()
        )
    }
    fn take(&mut self, n: usize) -> &'a str {
        let (x, y) = self.0.split_at(n);
        self.0 = y;
        x
    }
    fn int(&mut self) -> u32 {
        let n = self.0.bytes().take_while(u8::is_ascii_digit).count();
        self.take(n).parse().unwrap()
    }
    fn n(&mut self) -> u32 {
        let n = self.int();
        self.tag(":");
        n
    }
    fn length(&mut self) -> usize {
        let n = self.0.bytes().take_while(u8::is_ascii_digit).count();
        let size = self.take(n).parse().unwrap();
        self.tag(":");
        size
    }
    fn text(&mut self) -> String {
        let n = self.length();
        self.take(n).to_owned()
    }
    fn range(&mut self) -> Range {
        Range::new(self.n(), self.n())
    }
    fn comma(&mut self) -> u32 {
        self.tag(",");
        self.int()
    }
    fn bounds(&mut self) -> Range {
        self.tag("[");
        Range::new(self.int(), self.comma())
    }
    fn quoted(&mut self) -> String {
        self.tag("\"");
        let mut out = String::new();
        loop {
            let n = self.0.find(['"', '\\']).unwrap();
            out.push_str(self.take(n));
            if self.eat("\"") {
                return out;
            }
            self.tag("\\");
            match self.take(1) {
                "n" => out.push('\n'),
                "u" => out
                    .push(char::from_u32(u32::from_str_radix(self.take(4), 16).unwrap()).unwrap()),
                x => out.push_str(x),
            }
        }
    }
    fn embed(&mut self) -> Embed {
        let provider = match self.text().as_str() {
            "youtube" => Provider::YouTube,
            "x" => Provider::X,
            "instagram" => Provider::Instagram,
            "tiktok" => Provider::TikTok,
            _ => unreachable!(),
        };
        Embed {
            provider,
            id: self.text(),
            url: self.text(),
            frame: self.text(),
            poster: self.text(),
        }
    }
    fn role(&mut self) -> AtomRole {
        match self.n() {
            0 => AtomRole::Button,
            1 => AtomRole::Link,
            _ => unreachable!(),
        }
    }
}
const PART: usize = 1 << 20;
fn parts(mut s: &str, mut visit: impl FnMut(u32, u32, &[u8])) {
    let mut first = 1;
    loop {
        let (piece, rest) = s.split_at(s.floor_char_boundary(PART.min(s.len())));
        visit(first, rest.is_empty() as u32, piece.as_bytes());
        if rest.is_empty() {
            break;
        }
        first = 0;
        s = rest;
    }
}
fn command_code(n: &str, a: &str) -> u32 {
    let mut state = k::md_name(&n.as_bytes()[..n.len().min(PART)]).unwrap();
    parts(a, |first, last, bytes| {
        state = k::md_argument(state, first, last, bytes).unwrap();
    });
    state
}
fn append_quoted(dst: &mut String, s: &str) {
    let mut buf = vec![0; 6 * PART.min(s.len()) + 2];
    parts(s, |first, last, bytes| {
        let n = k::md_json_part(first, last, bytes, &mut buf).unwrap();
        dst.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap())
    });
}
fn schema(out: &mut String, field: u32, form: u32, role: u32, first: bool) {
    let mut buf = [0u8; 32];
    let n = pg::pg_schema(field, form, role, first as u32, &mut buf).unwrap();
    out.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());
}
impl Atoms {
    fn fields(&self) -> (String, String) {
        let mut kinds = String::new();
        schema(&mut kinds, 0, 0, 0, true);
        for (i, k) in self.kinds.iter().enumerate() {
            schema(&mut kinds, 1, 0, 0, i == 0);
            append_quoted(&mut kinds, &k.name);
            let prefix;
            let (tag, value) = match &k.form {
                AtomForm::Scheme(s) => (1, Some(s.as_str())),
                AtomForm::Relative => (2, None),
                AtomForm::Prefix(p) => {
                    prefix = p.iter().collect::<String>();
                    (3, Some(prefix.as_str()))
                }
            };
            schema(&mut kinds, 2, tag, 0, false);
            if let Some(v) = value {
                append_quoted(&mut kinds, v);
            }
            let role = match k.role {
                AtomRole::Button => 0,
                AtomRole::Link => 1,
            };
            schema(&mut kinds, 3, 0, role, false);
        }
        schema(&mut kinds, 13, 0, 0, false);
        let mut faces = String::new();
        schema(&mut faces, 0, 0, 0, true);
        for (i, (s, f)) in self.faces.iter().enumerate() {
            for (field, value) in [
                s,
                &f.label,
                &f.icon,
                &f.title,
                &f.color,
                &f.background_color,
                &f.direction,
                &f.aria_label,
            ]
            .into_iter()
            .enumerate()
            {
                schema(&mut faces, 4 + field as u32, 0, 0, i == 0);
                append_quoted(&mut faces, value);
            }
            schema(&mut faces, 12, 0, 0, false);
        }
        schema(&mut faces, 13, 0, 0, false);
        (kinds, faces)
    }
    fn load(k: &str, f: &str, mode: u32) -> Self {
        let result = output(dispatch(12, "", Range::default(), "", k, f, mode));
        let mut d = Read(&result);
        let mut a = Self::default();
        while !d.eat(";") {
            let name = d.text();
            let role = d.role();
            let tag = d.n();
            let x = d.text();
            let form = match tag {
                1 => AtomForm::Scheme(x),
                2 => AtomForm::Relative,
                3 => AtomForm::Prefix(x.chars().collect()),
                _ => unreachable!(),
            };
            a.kinds.push(AtomKind { name, role, form });
        }
        while !d.0.is_empty() {
            let key = d.text();
            // K emits strictly sorted unique keys. Reject any ordering or
            // duplicate error before BTreeMap could conceal it.
            assert!(a.faces.last_key_value().is_none_or(|(prev, _)| prev < &key));
            a.faces.insert(
                key,
                AtomFace {
                    label: d.text(),
                    icon: d.text(),
                    title: d.text(),
                    color: d.text(),
                    background_color: d.text(),
                    direction: d.text(),
                    aria_label: d.text(),
                },
            );
        }
        a
    }
    pub fn parse(k: &str, f: &str) -> Self {
        Self::load(k, f, 0)
    }
    pub fn spoken(&self) -> Self {
        let (k, f) = self.fields();
        Self::load(&k, &f, 3)
    }
    pub fn is_empty(&self) -> bool {
        k::md_empty(u32::try_from(self.kinds.len()).unwrap_or(u32::MAX)).unwrap() == 1
    }
    pub fn face(&self, s: &str) -> Option<&AtomFace> {
        let slot = configured(38, s, Range::default(), self)
            .parse::<usize>()
            .ok()?;
        self.faces.values().nth(slot.checked_sub(1)?)
    }
}
pub fn style(s: &str, r: Option<Range>) -> Styled {
    style_with(s, r, &Atoms::default())
}
pub fn style_with(s: &str, r: Option<Range>, a: &Atoms) -> Styled {
    use ParagraphKind as P;
    let result = configured(1 + r.is_some() as u32, s, r.unwrap_or_default(), a);
    let mut d = Read(&result);
    let mut v = Styled::default();
    d.tag("{\"p\":[");
    while !d.eat("]") {
        d.eat(",");
        let range = d.bounds();
        let tag = d.comma();
        let n = u8::try_from(d.comma()).unwrap();
        let kind = match tag {
            0 => P::Body,
            1 => P::Heading(n),
            2 => P::Bullet,
            3 => P::Ordered,
            4 => P::Task(n != 0),
            5 => P::Rule,
            6 => P::Fence,
            7 => P::Code(String::new()),
            8 => P::Footnote,
            9 => P::Table,
            10 => P::Embed,
            11 => P::Image,
            12 => P::Video,
            _ => unreachable!(),
        };
        v.paragraphs.push(Paragraph {
            range,
            kind,
            content: 0,
            depth: u8::try_from(d.comma()).unwrap(),
            quote: u8::try_from(d.comma()).unwrap(),
        });
        d.tag("]");
    }
    d.tag(",\"s\":[");
    while !d.eat("]") {
        d.eat(",");
        let range = d.bounds();
        let style = u8::try_from(d.comma()).unwrap();
        d.tag(",");
        v.spans.push(Span {
            range,
            style,
            href: d.quoted(),
        });
        d.tag("]");
    }
    d.tag(",\"h\":[");
    while !d.eat("]") {
        d.eat(",");
        v.hidden.push(d.bounds());
        d.tag("]");
    }
    d.tag(",\"r\":[");
    while !d.eat("]") {
        d.eat(",");
        let range = d.bounds();
        let tag = d.comma();
        d.tag(",");
        let x = d.quoted();
        d.tag("]");
        let with = match tag {
            0 => Replacement::Bullet,
            1 | 2 => Replacement::TaskBox(tag == 2),
            3 => Replacement::Rule,
            4 => Replacement::Footnote(x),
            _ => unreachable!(),
        };
        v.replaced.push(Replaced { range, with });
    }
    d.tag("}");
    for p in &mut v.paragraphs {
        p.content = d.n();
        if let P::Code(lang) = &mut p.kind {
            *lang = d.text()
        }
    }
    d.tag(";");
    while !d.eat(";") {
        let label = d.text();
        let ordinal = d.n();
        let mut references = vec![];
        while !d.eat(";") {
            references.push(d.range())
        }
        let definition = (!d.eat("-")).then(|| d.range());
        v.footnotes.push(Footnote {
            label,
            ordinal,
            references,
            definition,
        });
    }
    while !d.eat(";") {
        v.links.push(LinkSyntax {
            open: d.range(),
            close: d.range(),
        })
    }
    while !d.eat(";") {
        v.delimiters.push((d.range(), d.range()))
    }
    while !d.0.is_empty() {
        v.atoms.push(Atom {
            range: d.range(),
            kind: d.n() as usize,
            source: d.text(),
            href: d.text(),
            label: d.text(),
        })
    }
    v
}
pub fn plain(s: &str) -> String {
    output(dispatch(3, s, Range::new(0, u32::MAX), "", "", "", 4))
}
pub fn plain_with(s: &str, a: &Atoms) -> String {
    let (k, f) = a.fields();
    output(dispatch(3, s, Range::new(0, u32::MAX), "", &k, &f, 6))
}
pub fn plain_range(s: &str, r: Range, a: &Atoms) -> String {
    configured(3, s, r, a)
}
pub fn embed(s: &str) -> Option<Embed> {
    let o = call(4, s, Range::default(), "");
    (!o.is_empty()).then(|| Read(&o).embed())
}
impl Provider {
    pub fn name(self) -> &'static str {
        let result = call(39, "", Range::caret(self as u32 + 1), "");
        let name = Read(&result).text();
        [/*provider literals*/]
            .into_iter()
            .find(|&s| s == name)
            .unwrap()
    }
}
pub fn video(s: &str) -> bool {
    if s.len() <= PART {
        return k::md_video(s.as_bytes()).unwrap() == 1;
    }
    let mut state = 0;
    parts(s, |_, _, bytes| state = k::md_path(state, bytes).unwrap());
    k::md_suffix(state).unwrap() == 1
}
pub fn segments(s: &str, n: usize) -> Vec<Segment<'_>> {
    segs(s, n, 5)
}
pub fn segments_with_fences(s: &str, n: usize) -> Vec<Segment<'_>> {
    segs(s, n, 6)
}
fn segs(s: &str, n: usize, op: u32) -> Vec<Segment<'_>> {
    if s.len() > BANK {
        return read_segments(
            s,
            output(wide(
                op,
                Range {
                    start: n as u32,
                    end: (n >> 32) as u32,
                },
                0,
                s,
                "",
                "",
                "",
            )),
        );
    }
    let limit = u32::try_from(n).unwrap_or(u32::MAX);
    read_segments(s, call(op, s, Range::caret(limit), ""))
}
fn read_segments(s: &str, result: String) -> Vec<Segment<'_>> {
    let mut d = Read(&result);
    let mut v = vec![];
    let borrow = |d: &mut Read| {
        let start = d.length();
        &s[start..start + d.length()]
    };
    let target = |d: &mut Read| {
        // A retry can promote even a single-slice document to staged K.
        if d.eat("18446744073709551615:") || (s.len() <= BANK && d.eat("4294967295:")) {
            Cow::Owned(d.text())
        } else {
            Cow::Borrowed(borrow(d))
        }
    };
    while !d.0.is_empty() {
        v.push(match d.take(1) {
            "T" => Segment::Text(borrow(&mut d)),
            "I" => Segment::Image {
                caption: borrow(&mut d),
                src: target(&mut d),
            },
            "V" => Segment::Video {
                caption: borrow(&mut d),
                src: target(&mut d),
            },
            "E" => Segment::Embed {
                caption: borrow(&mut d),
                embed: d.embed(),
            },
            "A" => {
                let mut rows = vec![];
                while !d.eat(";") {
                    let mut row = vec![];
                    while !d.eat(";") {
                        row.push(borrow(&mut d))
                    }
                    rows.push(row)
                }
                Segment::Table { rows }
            }
            "F" => Segment::Fence {
                lang: borrow(&mut d),
                body: borrow(&mut d),
                closed: d.n() != 0,
            },
            "W" => Segment::Widget {
                kind: borrow(&mut d),
                body: borrow(&mut d),
                closed: d.n() != 0,
            },
            _ => unreachable!(),
        });
    }
    v
}
pub fn pieces(s: &str) -> Vec<Piece> {
    pieces_with(s, &Atoms::default())
}
pub fn pieces_with(s: &str, a: &Atoms) -> Vec<Piece> {
    let result = configured(7, s, Range::default(), a);
    let mut d = Read(&result);
    let mut v = vec![];
    while !d.eat(";") {
        let text = d.text();
        let scale = f32::from_bits(d.n());
        let weight = u16::try_from(d.n()).unwrap();
        let italic = d.n() != 0;
        let mono = d.n() != 0;
        let strike = d.n() != 0;
        let role = [Role::Ink, Role::Code, Role::Link, Role::Marker, Role::Quote][d.n() as usize];
        let indent = f32::from_bits(d.n());
        let hang = d.n() != 0;
        let href = d.text();
        let source = (!d.eat("-")).then(|| d.range());
        let atom = if d.eat(";") {
            None
        } else {
            let x = AtomPiece {
                role: d.role(),
                kind: d.text(),
                icon: d.text(),
                title: d.text(),
                href: d.text(),
                source: d.text(),
                color: d.text(),
                background_color: d.text(),
                direction: d.text(),
                aria_label: d.text(),
            };
            d.tag(";");
            Some(Box::new(x))
        };
        v.push(Piece {
            text,
            scale,
            weight,
            italic,
            mono,
            strike,
            role,
            indent,
            hang,
            href,
            source,
            atom,
        });
    }
    v
}
pub fn spoken(pieces: &[Piece]) -> String {
    let mut arg = String::new();
    for p in pieces {
        txt(&mut arg, &p.text);
        txt(&mut arg, p.atom.as_ref().map_or("", |t| &t.aria_label))
    }
    call(20, "", Range::default(), &arg)
}
pub fn reply_runs(s: &str) -> Option<Vec<ReplyRun>> {
    // A first part already exceeds K's complete reply budget.
    let first = &s[..s.floor_char_boundary(s.len().min(PART))];
    let result = call(10, first, Range::default(), "");
    if result.is_empty() {
        return None;
    }
    let mut d = Read(&result);
    let mut v = vec![];
    while !d.0.is_empty() {
        v.push(ReplyRun {
            text: d.text(),
            strong: d.n() != 0,
            code: d.n() != 0,
        })
    }
    Some(v)
}
pub fn selection(s: &str, r: Range) -> Selection {
    let result = call(15, s, r, "");
    let mut d = Read(&result);
    Selection {
        formats: d.text(),
        mixed: d.n() != 0,
        link: d.text(),
        unavailable: d.text(),
    }
}
fn command_tag(c: &Command) -> (u32, String) {
    use Command::*;
    let n = match c {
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
    let arg = match c {
        Link(t) | Figure(t) => t.clone(),
        Heading(x) => digits((*x).into()),
        _ => String::new(),
    };
    (n, arg)
}
pub fn edit(s: &str, r: Range, c: Command) -> Edit {
    let (op, arg) = command_tag(&c);
    let result = call(op + 20, s, r, &arg);
    let mut d = Read(&result);
    let mut v = Edit::default();
    d.tag("{\"replacements\":[");
    while !d.eat("]") {
        d.eat(",");
        let r = d.bounds();
        d.tag(",");
        v.replacements.push((r, d.quoted()));
        d.tag("]");
    }
    d.tag(",\"selection\":");
    v.selection = d.bounds();
    d.tag("]}");
    v
}
impl Edit {
    pub fn apply(&self, s: &str) -> String {
        let mut v = String::new();
        for (r, t) in &self.replacements {
            pair(&mut v, *r);
            txt(&mut v, t)
        }
        call(19, s, Range::default(), &v)
    }
}
pub mod wire {
    use super::*;
    pub fn command(n: &str, a: &str) -> Option<Command> {
        use Command::*;
        let code = command_code(n, a);
        Some(match code & 255 {
            1 => Bold,
            2 => Italic,
            3 => Code,
            4 => Strike,
            5 => Link(a.into()),
            6 => Heading(u8::try_from(code >> 8).unwrap()),
            7 => Bullet,
            8 => Ordered,
            9 => Task,
            10 => Quote,
            11 => CodeBlock,
            12 => Footnote,
            13 => Figure(a.into()),
            14 => Indent,
            15 => Outdent,
            16 => ToggleTask,
            17 => Newline,
            _ => return None,
        })
    }
    pub fn json_string(dst: &mut String, s: &str) {
        append_quoted(dst, s)
    }
    pub fn style(s: &str, r: Option<Range>) -> String {
        call(13 + r.is_some() as u32, s, r.unwrap_or_default(), "")
    }
    pub fn selection(s: &str, r: Range) -> String {
        call(8, s, r, "")
    }
    pub fn selection_with(s: &str, r: Range, a: &Atoms) -> String {
        configured(8, s, r, a)
    }
    fn send_edit(s: &str, r: Range, n: &str, a: &str) -> String {
        let mut payload = String::new();
        txt(&mut payload, n);
        payload.push_str(a);
        call(9, s, r, &payload)
    }
    pub fn edit(s: &str, r: Range, n: &str, a: &str) -> String {
        if n.len() > PART || a.len() > PART {
            // Only Link and Figure carry a string. Marshal the value K decoded.
            let code = command_code(n, a);
            let level;
            let payload = match code & 255 {
                0 => return send_edit(s, r, "", ""),
                5 | 13 => a,
                6 => {
                    level = digits(code >> 8);
                    &level
                }
                _ => "",
            };
            return send_edit(s, r, n, payload);
        }
        send_edit(s, r, n, a)
    }
    pub fn styled(v: &Styled) -> String {
        use ParagraphKind as P;
        let mut o = String::new();
        num(&mut o, v.paragraphs.len());
        for p in &v.paragraphs {
            pair(&mut o, p.range);
            let (k, l) = match &p.kind {
                P::Body => (0, 0),
                P::Heading(n) => (1, *n),
                P::Bullet => (2, 0),
                P::Ordered => (3, 0),
                P::Task(c) => (4, *c as u8),
                P::Rule => (5, 0),
                P::Fence => (6, 0),
                P::Code(_) => (7, 0),
                P::Footnote => (8, 0),
                P::Table => (9, 0),
                P::Embed => (10, 0),
                P::Image => (11, 0),
                P::Video => (12, 0),
            };
            num(&mut o, k);
            num(&mut o, l);
            num(&mut o, p.depth);
            num(&mut o, p.quote);
        }
        num(&mut o, v.spans.len());
        for p in &v.spans {
            pair(&mut o, p.range);
            num(&mut o, p.style);
            txt(&mut o, &p.href)
        }
        num(&mut o, v.hidden.len());
        for p in &v.hidden {
            pair(&mut o, *p)
        }
        num(&mut o, v.replaced.len());
        for p in &v.replaced {
            pair(&mut o, p.range);
            let (k, s) = match &p.with {
                Replacement::Bullet => (0, ""),
                Replacement::TaskBox(t) => (1 + *t as u32, ""),
                Replacement::Rule => (3, ""),
                Replacement::Footnote(t) => (4, t.as_str()),
            };
            num(&mut o, k);
            txt(&mut o, s)
        }
        call(18, "", Range::default(), &o)
    }
}
// Only the private unit test requests these fields of Analysis.
#[cfg(test)]
struct Construct {
    inner: std::ops::Range<usize>,
}
#[cfg(test)]
struct Analysis {
    blocks: Vec<()>,
    constructs: Vec<Construct>,
}
#[cfg(test)]
fn analyze_selection(s: &str, r: &std::ops::Range<usize>) -> Analysis {
    let Reply::Small(w) = dispatch(
        16,
        s,
        Range::new(r.start as u32, r.end as u32),
        "",
        "",
        "",
        0,
    ) else {
        unreachable!()
    };
    let constructs = (0..word(&w, 7))
        .map(|i| {
            let p = word(&w, 6) + i * 8;
            Construct {
                inner: word(&w, p + 1) - 128..word(&w, p + 2) - 128,
            }
        })
        .collect();
    Analysis {
        blocks: vec![(); word(&w, 5)],
        constructs,
    }
}
