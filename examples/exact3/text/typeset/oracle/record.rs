use exact_layout::*;
use exact_text::{
    items::{Flow, Items},
    lines::{Exclusions, Line, Settings},
    whitespace,
};
use exact_text_typeset::{self as stock, ParagraphLines, Refusal, Typesetter};
use std::cell::RefCell;
mod cases {
    include!("../cases.rs");
}
mod wire {
    include!("../pack.rs");
}

#[derive(Default)]
struct Log {
    bytes: Vec<u8>,
    lines: Vec<Line>,
    calls: [usize; 7],
    objects: String,
    observing: bool,
}
thread_local! {static LOG:RefCell<Log>=RefCell::default();}
fn put(x: u32) {
    LOG.with(|l| l.borrow_mut().bytes.extend(x.to_le_bytes()));
}
fn blob(x: &[u8]) {
    put(x.len() as u32);
    LOG.with(|l| l.borrow_mut().bytes.extend_from_slice(x));
}
fn event(tag: u32) {
    put(tag);
    LOG.with(|l| l.borrow_mut().calls[tag as usize] += 1);
}
fn law(
    lines: &[Line],
    flow: &Flow,
    styles: &[TextStyle],
    direction: Direction,
) -> Result<(), String> {
    let result = stock::law(lines, flow, styles, direction);
    event(0);
    blob(flow.text.as_bytes());
    let packet = wire::pack(lines, flow, styles, direction).unwrap();
    put(packet.len() as u32);
    for w in packet {
        put(w);
    }
    blob(result.as_ref().err().map_or(&[][..], |e| e.as_bytes()));
    result
}
fn object(line: &Line) -> u32 {
    LOG.with(|l| {
        let mut l = l.borrow_mut();
        if let Some(i) = l.lines.iter().position(|x| x == line) {
            return i as u32 + 1;
        }
        l.lines.push(line.clone());
        let id = l.lines.len() as u32;
        l.objects.push_str(&format!("line {id} {line:?}\n"));
        id
    })
}
struct EngineTypesetter<S>(stock::EngineTypesetter<S>);
impl<S> EngineTypesetter<S> {
    fn new(shaper: S) -> Self {
        Self(stock::EngineTypesetter::new(shaper))
    }
}
struct Reader(Box<dyn ParagraphLines>);
impl<S: Shaper + 'static> Typesetter for EngineTypesetter<S> {
    fn paragraph(
        &mut self,
        i: &Items,
        t: &[TextStyle],
        s: &Settings,
    ) -> Result<Box<dyn ParagraphLines>, Refusal> {
        let r = self.0.paragraph(i, t, s);
        event(1);
        put(s.width.raw() as u32);
        put(s.indent.raw() as u32);
        let (kind, value) = match t
            .first()
            .and_then(|x| x.properties.as_ref())
            .map(|p| p.indent.amount)
        {
            Some(LengthValue::Percent(v)) => (2, v.to_bits()),
            Some(LengthValue::Px(v)) if v != 0. => (1, v.to_bits()),
            _ => (0, 0),
        };
        put(kind);
        put(value);
        let err = r.as_ref().err().map_or("", |e| e.0);
        blob(err.as_bytes());
        LOG.with(|l| {
            l.borrow_mut().objects.push_str(&format!(
                "prepare {:?} {:?} {t:?} {s:?}\n",
                i.text(),
                i.items()
            ))
        });
        Ok(Box::new(Reader(r?)))
    }
}
impl ParagraphLines for Reader {
    fn next_line(&mut self, e: Option<&Exclusions<'_>>) -> Result<Option<Line>, Refusal> {
        // Record the outermost callback. A custom breaker may edit a line
        // after calling the engine and before returning it to the collector.
        let inner = LOG.with(|l| std::mem::replace(&mut l.borrow_mut().observing, true));
        let r = self.0.next_line(e);
        if inner {
            return r;
        }
        LOG.with(|l| l.borrow_mut().observing = false);
        event(2);
        put(e.is_some() as u32);
        put(r.as_ref().ok().and_then(|v| v.as_ref()).map_or(0, object));
        put(r
            .as_ref()
            .ok()
            .and_then(|v| v.as_ref())
            .map_or(0, |l| l.origin.raw() as u32));
        blob(r.as_ref().err().map_or("", |e| e.0).as_bytes());
        r
    }
    fn rewind(&mut self, s: &Settings) {
        event(3);
        put(s.width.raw() as u32);
        put(s.indent.raw() as u32);
        self.0.rewind(s)
    }
}
fn finish(r: &Result<Vec<Line>, Refusal>) {
    event(5);
    blob(r.as_ref().err().map_or("", |e| e.0).as_bytes());
    put(r.as_ref().map_or(0, |v| v.len()) as u32);
    if let Ok(v) = r {
        for l in v {
            put(object(l));
        }
    }
}
struct Tap<'a>(&'a mut dyn Typesetter);
impl Typesetter for Tap<'_> {
    fn paragraph(
        &mut self,
        i: &Items,
        t: &[TextStyle],
        s: &Settings,
    ) -> Result<Box<dyn ParagraphLines>, Refusal> {
        Ok(Box::new(Reader(self.0.paragraph(i, t, s)?)))
    }
}
fn lines(
    t: &mut dyn Typesetter,
    i: &Items,
    styles: &[TextStyle],
    s: &Settings,
    e: Option<&Exclusions<'_>>,
) -> Result<Vec<Line>, Refusal> {
    event(4);
    let r = stock::lines(&mut Tap(t), i, styles, s, e);
    finish(&r);
    r
}
fn rest(p: &mut dyn ParagraphLines, e: Option<&Exclusions<'_>>) -> Result<Vec<Line>, Refusal> {
    event(6);
    let r = stock::rest(p, e);
    finish(&r);
    r
}

fn extra() {
    let mut seed = 0x2134abcd_u32;
    let mut engine = EngineTypesetter::new(DeterministicShaper::default());
    for (text, mode) in [("\n", WhiteSpace::Pre), ("ab\u{ad} cd", WhiteSpace::Normal)] {
        let i = Items::plain(text);
        let t = [TextStyle {
            white_space: mode,
            ..Default::default()
        }];
        let s = Settings {
            width: LayoutUnit::from_raw(2048),
            ..Default::default()
        };
        let mut v = lines(&mut engine, &i, &t, &s, None).unwrap();
        let l = &mut v[0];
        if mode == WhiteSpace::Pre {
            l.text_ranges.push(l.text_ranges[0].clone());
        } else {
            l.glyphs.last_mut().unwrap().source.end = 5;
        }
        assert!(law(&v, &whitespace::phase_one(&i, &t), &t, s.direction).is_err());
    }
    for trial in 0..96 {
        let mut text = String::new();
        for _ in 0..(trial % 16 + 1) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            text.push(
                [
                    'a', 'b', ' ', '\t', '\n', 'é', 'א', '\u{ad}', '\u{200e}', '🌅',
                ][(seed as usize >> 8) % 10],
            );
        }
        let i = Items::plain(&text);
        let t = [TextStyle {
            white_space: [
                WhiteSpace::Normal,
                WhiteSpace::Pre,
                WhiteSpace::PreLine,
                WhiteSpace::PreWrap,
                WhiteSpace::BreakSpaces,
                WhiteSpace::Nowrap,
            ][trial % 6],
            ..Default::default()
        }];
        let s = Settings {
            width: LayoutUnit::from_raw((seed % 9000) as i32),
            direction: if trial % 2 == 0 {
                Direction::Ltr
            } else {
                Direction::Rtl
            },
            ..Default::default()
        };
        let mut v = lines(&mut engine, &i, &t, &s, None).unwrap();
        let f = whitespace::phase_one(&i, &t);
        let _ = law(&v, &f, &t, s.direction);
        if let Some(l) = v.first_mut() {
            match trial % 4 {
                0 => l.baseline = LayoutUnit::MAX,
                1 => l.bytes.end = 0,
                2 => l.forced = !l.forced,
                _ => l.source.end += 1,
            }
            let _ = law(&v, &f, &t, s.direction);
        }
    }
    let t = [TextStyle {
        white_space: WhiteSpace::Pre,
        ..Default::default()
    }];
    for (text, dir, n) in [
        ("a\tb", Direction::Ltr, 0),
        ("ab", Direction::Rtl, 1),
        ("a\tb", Direction::Ltr, 2),
        ("a\tb", Direction::Ltr, 3),
        ("éa", Direction::Ltr, 4),
        ("abc", Direction::Ltr, 5),
        ("a\tb", Direction::Ltr, 6),
        ("a\tb", Direction::Ltr, 7),
        ("a\tb", Direction::Ltr, 8),
    ] {
        let i = Items::plain(text);
        let mut v = lines(
            &mut engine,
            &i,
            &t,
            &Settings {
                direction: dir,
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let l = &mut v[0];
        match n {
            0 => l.text_ranges[0].glyphs_before = 100,
            1 => {
                l.glyphs
                    .iter_mut()
                    .find(|g| g.source.start == 0)
                    .unwrap()
                    .source
                    .end = 2
            }
            2 => l.text_ranges[0].range.position.y = LayoutUnit::ZERO,
            3 => {
                let extra = l.text_ranges[0].clone();
                l.text_ranges.push(extra);
            }
            4 => l.glyphs[0].source.end = 1,
            5 => {
                l.glyphs[0].inline = LayoutUnit::from_raw(-5);
                l.glyphs.insert(1, l.glyphs[0].clone());
            }
            6 => {
                let r = &mut l.text_ranges[0];
                r.range.width = LayoutUnit::from_raw(-1);
                r.advance = r.range.width;
            }
            7 => {
                l.text_ranges[0].range.position.x =
                    l.text_ranges[0].range.position.x + LayoutUnit::from_raw(2)
            }
            _ => {
                l.text_ranges[0].range.position.x =
                    l.text_ranges[0].range.position.x + LayoutUnit::from_raw(3)
            }
        }
        let _ = law(&v, &whitespace::phase_one(&i, &t), &t, dir);
    }
}
#[path = "../audit.rs"]
mod audit;
fn main() {
    audit::missing_styles(|v, f, panic| {
        event(0);
        blob(f.text.as_bytes());
        let packet = wire::pack(v, f, &[], Direction::Ltr).unwrap();
        put(packet.len() as u32);
        for word in packet {
            put(word);
        }
        // Reserved result for a bounds panic. No diagnostic bytes follow.
        put(if panic.is_some() { 0xfffffffd } else { 0 });
    });
    audit::cases(|v, f, t| {
        let _ = law(v, f, t, Direction::Ltr);
    });
    cases::run();
    extra();
    LOG.with(|l|{
        let l=l.borrow();
        std::fs::write("vectors.bin",&l.bytes).unwrap();
        std::fs::write("objects.txt",&l.objects).unwrap();
        let [laws,starts,reads,rewinds,all,results,rest]=l.calls;
        std::fs::write("counts.txt",format!("12 tests, {laws} laws, {starts} preparations, {reads} reads, {rewinds} rewinds, {all} lines, {rest} rest, {results} collections, {} distinct line objects",l.lines.len())).unwrap();
    });
}
