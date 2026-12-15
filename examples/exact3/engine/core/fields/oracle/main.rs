// Vectors from the public interface of the unmodified crate: the column
// value rule and column sets through the product link, field bindings
// through a real session, and the display helpers.
use exact_core::scene_delta::columns::{link, Kind, Link, Set, Value};
use exact_core::scene_delta::{DisplayFields, Field, Operand, Properties, StringProperty};
use exact_core::scene_names::Names;
use exact_core::style_ir::StylePropId;
use exact_core::{CoreFault, CoreSession};
use std::rc::Rc;

fn number(n: f64, out: &mut String) {
    out.push_str(&format!("#{n}"));
}
const REAL: Link = link(number);
static LINK: Link = link(number);

#[derive(Default)]
struct W(Vec<u8>);
impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v)
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes())
    }
    fn u64(&mut self, v: u64) {
        self.0.extend(v.to_le_bytes())
    }
    fn bytes(&mut self, b: &[u8]) {
        self.u32(b.len() as u32);
        self.0.extend_from_slice(b)
    }
    fn save(self, key: &str) {
        std::fs::write(format!("{key}.bin"), self.0).unwrap()
    }
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
fn fault(e: CoreFault) -> u32 {
    match e {
        CoreFault::TypeMismatch => 8,
        CoreFault::OutOfBounds => 10,
        CoreFault::AllocationRefused => 11,
        CoreFault::MalformedStyle => 15,
        CoreFault::StaleSlot => 17,
        CoreFault::StaleBase => 18,
        other => 100 + format!("{other:?}").len() as u32,
    }
}
fn kind(k: u32) -> Kind {
    [Kind::Str, Kind::Bool, Kind::Int, Kind::Float][k as usize]
}

const SPECIAL: [u64; 24] = [
    0,
    0x8000000000000000,
    0x3ff0000000000000,
    0xbff0000000000000,
    0x4004000000000000,
    0xc008000000000000,
    0x43e158e460913d00, // 1e19
    0xc3e158e460913d00,
    0x43e0000000000000, // 2^63
    0xc3e0000000000000, // -2^63
    0x43dfffffffffffff, // largest below 2^63
    0xc3e0000000000001, // just below -2^63
    0x4340000000000001, // 2^53 + 2
    0x7ff8000000000000,
    0xfff8000000000000,
    0x7ff0000000000001,
    0x7ff0000000000000,
    0xfff0000000000000,
    1,
    0x3fb999999999999a, // 0.1
    0x4028000000000000, // 12
    0x3fe0000000000000, // 0.5
    0xbfe0000000000000,
    0x000fffffffffffff,
];

// The column value rule for every kind and operand.
fn values() {
    let mut w = W::default();
    let mut rng = Rng(0x9e3779b97f4a7c15);
    let mut cases: Vec<(u32, u64)> = vec![(0, 0), (0, 1), (1, 0), (1, 1), (2, 3), (4, 0)];
    for b in SPECIAL {
        cases.push((3, b));
    }
    for _ in 0..400 {
        let b = match rng.below(3) {
            0 => rng.next(),
            1 => (rng.below(1 << 20) as i64 - (1 << 19)) as f64 as u64 ^ 0,
            _ => ((rng.next() as i64 >> rng.below(64)) as f64).to_bits(),
        };
        let b = if b < 1 << 20 { (b as f64).to_bits() } else { b };
        cases.push((3, b));
    }
    let mut n = 0;
    let mut body = W::default();
    for k in 0..4 {
        for &(tag, bits) in &cases {
            let operand = match tag {
                0 => Operand::Text(if bits == 0 { "" } else { "a" }),
                1 => Operand::Bool(bits != 0),
                2 => Operand::Level(bits as u32),
                3 => Operand::Number(f64::from_bits(bits)),
                _ => Operand::Other,
            };
            let mut interned = None;
            let mut intern = |s: &str| -> Result<exact_core::scene_delta::Text, CoreFault> {
                interned = Some(s.to_string());
                Err(CoreFault::OutOfBounds)
            };
            let (status, word) = match (REAL.value)(&REAL, kind(k), operand, &mut intern) {
                Err(CoreFault::OutOfBounds) => {
                    let s = interned.unwrap();
                    if tag == 0 {
                        (256, 0)
                    } else {
                        let mut t = String::new();
                        number(f64::from_bits(bits), &mut t);
                        assert_eq!(s, t);
                        (257, 0)
                    }
                }
                Err(e) => (fault(e), 0),
                Ok(Value::Bool(b)) => (0, b as u64),
                Ok(Value::Int(i)) => (0, i as u64),
                Ok(Value::Float(f)) => (0, f),
                Ok(Value::Str(_)) => unreachable!(),
            };
            body.u32(k);
            body.u32(tag);
            body.u64(bits);
            body.u32(status);
            body.u64(word);
            n += 1;
        }
    }
    w.u32(n);
    w.0.extend(body.0);
    w.save("values");
}

const WORDS: [&str; 8] = ["", "word", "next", "é漢字", "#12", "a\0b", "lost", "true"];

struct Gen<'a> {
    rng: Rng,
    texts: &'a mut Vec<String>,
}
impl Gen<'_> {
    fn value(&mut self) -> (u32, u64, String) {
        let k = self.rng.below(4) as u32;
        match k {
            0 => {
                let i = self.rng.below(WORDS.len() as u64 + 1) as usize;
                let s = if i == WORDS.len() {
                    "x".repeat(self.rng.below(80) as usize)
                } else {
                    WORDS[i].to_string()
                };
                self.texts.push(s.clone());
                (0, 0, s)
            }
            1 => (1, self.rng.below(2), String::new()),
            2 => {
                let v = match self.rng.below(4) {
                    0 => i64::MIN as u64,
                    1 => i64::MAX as u64,
                    2 => self.rng.below(5).wrapping_sub(2),
                    _ => self.rng.next(),
                };
                (2, v, String::new())
            }
            _ => {
                let v = if self.rng.below(2) == 0 {
                    SPECIAL[self.rng.below(SPECIAL.len() as u64) as usize]
                } else {
                    self.rng.next()
                };
                (3, v, String::new())
            }
        }
    }
}

fn make(text: &mut impl FnMut(&str) -> exact_core::scene_delta::Text, k: u32, word: u64, s: &str) -> Value {
    match k {
        0 => Value::Str(text(s)),
        1 => Value::Bool(word != 0),
        2 => Value::Int(word as i64),
        _ => Value::Float(word),
    }
}

fn put_value(w: &mut W, v: Option<&Value>) {
    match v {
        None => {
            w.u8(4);
            w.u64(0);
            w.bytes(&[]);
        }
        Some(Value::Str(t)) => {
            w.u8(0);
            w.u64(0);
            w.bytes(t.try_string().unwrap().as_bytes());
        }
        Some(Value::Bool(b)) => {
            w.u8(1);
            w.u64(*b as u64);
            w.bytes(&[]);
        }
        Some(Value::Int(i)) => {
            w.u8(2);
            w.u64(*i as u64);
            w.bytes(&[]);
        }
        Some(Value::Float(f)) => {
            w.u8(3);
            w.u64(*f);
            w.bytes(&[]);
        }
    }
}

// A session supplies the shared text a string column holds.
fn texts() -> (CoreSession, exact_core::SlotId) {
    let mut s = CoreSession::new(1);
    let id = s.turn(|t| t.create_text("t")).unwrap();
    (s, id)
}

// Sequences of writes through the product link, from the law test's own
// writes and from a seeded generator.
fn column_sets() {
    let (mut session, id) = texts();
    let mut w = W::default();
    let mut rng = Rng(0x2545f4914f6cdd1d);
    let mut sequences: Vec<Vec<(u32, bool, u32, u64, String)>> = vec![vec![
        (40, true, 3, 2.5f64.to_bits(), String::new()),
        (7, true, 1, 1, String::new()),
        (9, true, 2, -3i64 as u64, String::new()),
        (8, true, 0, 0, "word".into()),
        (30, true, 0, 0, "#12".into()),
        (7, true, 1, 1, String::new()),
        (8, true, 0, 0, "next".into()),
        (60, false, 1, 0, String::new()),
        (7, false, 1, 0, String::new()),
        (8, false, 1, 0, String::new()),
        (9, false, 1, 0, String::new()),
        (30, false, 1, 0, String::new()),
        (40, false, 1, 0, String::new()),
        (40, false, 1, 0, String::new()),
    ]];
    let mut store = Vec::new();
    for _ in 0..150 {
        let mut g = Gen { rng: Rng(rng.next() | 1), texts: &mut store };
        let len = 1 + g.rng.below(24);
        let mut seq = vec![];
        for _ in 0..len {
            let column = match g.rng.below(6) {
                0 => 0,
                1 => 65535,
                2 => g.rng.below(65536) as u32,
                _ => g.rng.below(12) as u32 * 3,
            };
            let present = g.rng.below(4) != 0;
            let (k, word, s) = g.value();
            seq.push((column, present, k, word, s));
        }
        sequences.push(seq);
    }
    w.u32(sequences.len() as u32);
    for seq in sequences {
        let mut held: Option<Rc<dyn Set>> = None;
        w.u32(seq.len() as u32);
        for (column, present, k, word, s) in seq {
            let before = held.as_ref().map(|r| Rc::as_ptr(r) as *const u8);
            let mut intern = |x: &str| {
                session
                    .turn(|t| t.set_column(&LINK, id, 1, Kind::Str, Some(Operand::Text(x))))
                    .unwrap();
                let node = session.reader().get(id).unwrap();
                match node.properties.carried().unwrap().get(1) {
                    Some(Value::Str(t)) => t.clone(),
                    _ => unreachable!(),
                }
            };
            let v = present.then(|| make(&mut intern, k, word, &s));
            (REAL.write)(&mut held, column as u16, v.as_ref()).unwrap();
            let after = held.as_ref().map(|r| Rc::as_ptr(r) as *const u8);
            let outcome = if before == after {
                0
            } else if after.is_none() {
                1
            } else {
                2
            };
            w.u32(column);
            w.u8(present as u8);
            w.u8(k as u8);
            w.u64(word);
            w.bytes(s.as_bytes());
            w.u8(outcome);
            let mut wire = vec![];
            if let Some(set) = &held {
                set.encode(&mut wire);
                assert_eq!(wire.len(), set.bytes());
            }
            w.bytes(&wire);
            let probe = column.wrapping_add(rng.below(3) as u32).wrapping_sub(1) & 0xffff;
            w.u32(probe);
            put_value(&mut w, held.as_ref().and_then(|set| set.get(probe as u16)));
        }
    }
    w.save("sets");
}

fn navigation() {
    let mut w = W::default();
    let cases = [
        "auto", "none", "transparent", "", "Auto", "auto ", " none", "transparen", "transparentx", "AUTO",
        "nonee", "\u{0}", "autō",
    ];
    w.u32(cases.len() as u32);
    for c in cases {
        w.bytes(c.as_bytes());
        w.u32(Properties::navigation_mode(c).unwrap_or(3));
    }
    w.save("navigation");
}

fn border() {
    let mut w = W::default();
    w.u32(600 * 2);
    for p in 0..600u16 {
        for written in [false, true] {
            let r = Field::border(7, StylePropId(p), written);
            w.u32(p.into());
            w.u8(written as u8);
            match r {
                Some(Field::Border { ordinal, property }) => {
                    assert_eq!(ordinal, 7);
                    w.u32(property.into());
                }
                None => w.u32(u32::MAX),
                _ => unreachable!(),
            }
        }
    }
    w.save("border");
}

fn fields() -> Vec<(u32, u32, Field)> {
    let mut list = vec![
        (0, 3, Field::HostStyle(3)),
        (1, 37, Field::Border { ordinal: 2, property: 37 }),
        (1, 37 | 128, Field::Border { ordinal: 2, property: 37 | 128 }),
        (2, 0, Field::Text),
        (3, 0, Field::Role),
        (4, 0, Field::Heading),
        (5, 36, Field::Style(StylePropId(36), false)),
        (5, 3, Field::Style(StylePropId(3), true)),
        (7, 5, Field::Column(5, Kind::Bool)),
    ];
    for k in 0..13u8 {
        let p = [
            StringProperty::TestId,
            StringProperty::SemanticTag,
            StringProperty::NavigationKey,
            StringProperty::NavigationBack,
            StringProperty::Label,
            StringProperty::Value,
            StringProperty::RoleTokens,
            StringProperty::NavigationBar,
            StringProperty::NavigationScroll,
            StringProperty::Id,
            StringProperty::ImageSource,
            StringProperty::Href,
            StringProperty::Placeholder,
        ][k as usize];
        assert_eq!(p as u8, k);
        list.push((6, k.into(), Field::String(p)));
    }
    list
}

fn unsets() {
    let mut w = W::default();
    let list = fields();
    w.u32(list.len() as u32);
    for (tag, kind, f) in list {
        w.u32(tag);
        w.u32(kind);
        w.u8(f.unsets_on_refusal() as u8);
    }
    w.save("unsets");
}

fn authored() {
    let mut w = W::default();
    let mut n = 0;
    let mut body = W::default();
    for role in [None, Some(0), Some(1), Some(2), Some(u32::MAX)] {
        for label in [None, Some(""), Some("x")] {
            for default in [0, 1, u32::MAX] {
                for decorative in [false, true] {
                    for none in [7, 1] {
                        let d = DisplayFields {
                            typography: None,
                            role,
                            heading: None,
                            label: label.map(String::from),
                            text: None,
                        };
                        let r = d.authored_role(default, decorative, none);
                        body.u8(role.is_some() as u8);
                        body.u32(role.unwrap_or(0));
                        body.u8(label.is_some_and(|l| !l.is_empty()) as u8);
                        body.u32(default);
                        body.u8(decorative as u8);
                        body.u32(none);
                        body.u8(r.is_some() as u8);
                        body.u32(r.unwrap_or(0));
                        n += 1;
                    }
                }
            }
        }
    }
    w.u32(n);
    w.0.extend(body.0);
    w.save("authored");
}

const ROLES: [(&str, u32); 5] = [("button", 1), ("heading", 2), ("link", 3), ("BUTTON", 4), ("", 9)];

// Role bindings through a real session turn.
fn roles() {
    let mut w = W::default();
    let mut texts: Vec<String> = [
        "button", "BUTTON", "  heading  ", "", " ", "\u{a0}", "\u{3000}button", "\u{b}button",
        "x\u{b}button", "foo bar", "foo Link", "linkx link", "\tbutton\n", "\u{85}", "a\u{a0}button",
        "Button\u{c}heading", "bUtToN link", "\u{2028}", "\r\n", "headings heading", "lINK",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let pieces = ["button", "Heading", "link", "x", " ", "\t", "\u{a0}", "\u{b}", "\u{3000}", "é", "LINK"];
    let mut rng = Rng(77);
    for _ in 0..600 {
        let mut s = String::new();
        for _ in 0..rng.below(6) {
            s.push_str(pieces[rng.below(pieces.len() as u64) as usize]);
        }
        texts.push(s);
    }
    let mut table = W::default();
    for (t, r) in ROLES {
        table.u32(r);
        table.bytes(t.as_bytes());
    }
    w.bytes(&table.0);
    w.u32(texts.len() as u32);
    let mut s = CoreSession::new(1);
    let id = s.turn(|t| t.create_text("a")).unwrap();
    for text in texts {
        s.turn(|t| {
            t.set_role(id, Some(77))?;
            t.set_string_property(id, StringProperty::RoleTokens, "old")
        })
        .unwrap();
        s.turn(|t| Field::Role.set_string(t, id, &text, &ROLES)).unwrap();
        let node = s.reader().get(id).unwrap();
        w.bytes(text.as_bytes());
        w.u8(node.properties.role().is_some() as u8);
        w.u32(node.properties.role().unwrap_or(0));
        let tokens = node.properties.owned(StringProperty::RoleTokens).unwrap();
        w.u8(tokens.is_some() as u8);
        w.bytes(tokens.unwrap_or_default().as_bytes());
    }
    w.save("roles");
}

// Each binding with each operand, through a real turn and name index.
fn publish() {
    let mut w = W::default();
    let operands: [(u32, Option<Operand>); 7] = [
        (0, Some(Operand::Text("name"))),
        (0, Some(Operand::Text(""))),
        (1, Some(Operand::Bool(true))),
        (2, Some(Operand::Level(3))),
        (3, Some(Operand::Number(1.5))),
        (4, Some(Operand::Other)),
        (5, None),
    ];
    let list = fields();
    w.u32((list.len() * operands.len() * 2) as u32);
    for (tag, kind, field) in list {
        for (op_tag, operand) in operands {
            for styles in [false, true] {
                let mut s = CoreSession::new(1);
                let mut names = Names::default();
                let id = s.turn(|t| t.create_text("start")).unwrap();
                names.show(id, false).unwrap();
                s.turn(|t| t.set_heading_level(id, 5)).unwrap();
                let mut code = 0;
                let result = s.turn(|t| {
                    let r = if styles {
                        field.publish_selected::<true>(t, &mut names, id, operand, &ROLES)
                    } else {
                        field.publish_selected::<false>(t, &mut names, id, operand, &ROLES)
                    };
                    if let Err(e) = &r {
                        code = fault(*e);
                    }
                    r
                });
                assert_eq!(result.is_err(), code != 0);
                let node = s.reader().get(id).unwrap();
                w.u32(tag);
                w.u32(kind);
                w.u32(op_tag);
                w.bytes(match operand {
                    Some(Operand::Text(t)) => t.as_bytes(),
                    _ => &[],
                });
                w.u8(styles as u8);
                w.u32(code);
                w.bytes(node.text.try_string().unwrap().as_bytes());
                w.u64(node.properties.heading_level().map_or(0, |l| 1 << 32 | u64::from(l)));
                w.u64(node.properties.role().map_or(0, |l| 1 << 32 | u64::from(l)));
                let string = if tag == 6 {
                    node.properties
                        .string(fields()[9 + kind as usize].2.string_kind())
                        .map(|t| t.try_string().unwrap())
                } else {
                    None
                };
                w.u8(string.is_some() as u8);
                w.bytes(string.unwrap_or_default().as_bytes());
                let (shown, name) = names.role(id).unwrap();
                w.u8(shown as u8);
                w.u8(name.is_some() as u8);
                w.bytes(name.unwrap_or_default().as_bytes());
            }
        }
    }
    w.save("publish");
}

trait StringKind {
    fn string_kind(self) -> StringProperty;
}
impl StringKind for Field {
    fn string_kind(self) -> StringProperty {
        match self {
            Field::String(k) => k,
            _ => unreachable!(),
        }
    }
}

fn main() {
    values();
    column_sets();
    navigation();
    border();
    unsets();
    authored();
    roles();
    publish();
}
