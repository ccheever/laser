//! Encode private history through its public, pinned Debug representation.
//! No casts of Rust enum layout and no second implementation of the rules.
use crate::{fixtures, random_cases, word};
use exact_text::linebreak::{boundaries, mandatory, opportunities, BreakState};
use exact_text_tables::line_break_class;
use std::{collections::HashMap, fs};

pub(super) struct Names {
    chars: HashMap<String, u32>,
    classes: HashMap<String, u32>,
}

fn field<'a>(s: &'a str, name: &str) -> &'a str {
    s.split_once(name)
        .unwrap()
        .1
        .split_once([',', ' '])
        .unwrap()
        .0
}
impl Names {
    pub(super) fn new() -> Self {
        let mut classes = HashMap::new();
        for cp in 0..=0x10ffff {
            if let Some(ch) = char::from_u32(cp) {
                let c = line_break_class(ch);
                classes.insert(format!("{c:?}"), c as u32);
                if classes.len() == 49 {
                    break;
                }
            }
        }
        Self {
            chars: HashMap::new(),
            classes,
        }
    }

    fn token(&self, s: &str) -> u32 {
        if s.starts_with("None") {
            return u32::MAX;
        }
        let c = self.classes[field(s, "class: ")];
        let ch = s
            .split_once("ch: ")
            .unwrap()
            .1
            .split_once(", zwj_end: ")
            .unwrap()
            .0;
        let zwj = field(s, "zwj_end: ").parse::<bool>().unwrap();
        self.chars[ch] | (c << 21) | ((zwj as u32) << 27)
    }

    fn encode(&self, state: BreakState, dst: &mut Vec<u8>) {
        let s = format!("{state:?}");
        let last = self.token(s.split_once("last: ").unwrap().1);
        let before = self.token(s.split_once("before: ").unwrap().1);
        let ns = field(&s, "non_space: ");
        let mut flags = if ns == "None" {
            63
        } else {
            self.classes[ns.strip_prefix("Some(").unwrap().strip_suffix(')').unwrap()]
        };
        for (i, name) in [
            "initial_quote_after_prefix: ",
            "numeric: ",
            "numeric_close: ",
            "ri_odd: ",
        ]
        .iter()
        .enumerate()
        {
            flags |= (field(&s, name).parse::<bool>().unwrap() as u32) << (6 + i);
        }
        for w in [last, before, flags] {
            dst.extend(w.to_le_bytes());
        }
    }

    pub(super) fn record(&mut self, text: &str, state: BreakState, data: &mut Vec<u8>) {
        for ch in text.chars().chain(['A']) {
            self.chars.insert(format!("{ch:?}"), ch as u32);
        }
        let ops = opportunities(text, state);
        if state == BreakState::default() {
            assert!(ops.iter().map(|p| p.byte).eq(boundaries(text)));
        }
        word(data, text.len());
        word(data, ops.len());
        self.encode(state, data);
        data.extend(text.as_bytes());
        for op in ops {
            word(data, op.byte);
            word(data, op.forced as usize);
            self.encode(op.state, data);
            self.encode(op.after_lookahead, data);
        }
    }
}

pub fn harvest(corpus: &[&str]) {
    let mut rows = fixtures("LineBreak");
    assert_eq!(rows.len(), 47);
    rows.extend((0u8..128).map(|b| char::from(b).to_string()));
    rows.extend(
        [
            "",
            "a\r\n b",
            "1)€",
            "1/2%",
            "a (12.3)  🇦🇧🇨🇩 ก",
            "א‐a",
            "-Привет",
            "x -שלום",
            "¥(.1",
            "¥(x",
            "a\u{200d}漢",
            "a\u{200d}\u{301}漢",
            "a\u{200b}  b",
            " (  x",
            "— —",
            "a .1",
            "“ hello",
            "x ”", "x ”\n", "x ” ", "x ”\u{a0}", "x ”\u{2060}", "x ”)", "x ”“", "x ”.", "x ”\u{200b}",
            "。‘字’漢",
            "「漢」",
            "a\u{a0}b",
            "a\u{2060}b",
            "👩🏽",
            "🇨🇦🇺🇸🇲",
            "각가각",
            "◌\u{1b44}◌",
            "\u{301} \u{200d}",
            "aぁ",
            "ก้ก",
            "x\u{ad}y",
        ]
        .into_iter()
        .map(String::from),
    );
    rows.extend(random_cases("aא貓ぁ◌कก้\u{200d}\u{200b}\u{301}\u{2060}🇮🇳👩🏽\t \n\r\u{a0}.09/$%()\u{2028}각가각-‐«»“”\u{1b44}",384));
    let mut names = Names::new();
    let mut data = vec![];
    let mut count = 0;
    for text in &rows {
        names.record(text, BreakState::default(), &mut data);
        count += 1;
        if text == "a (12.3)  🇦🇧🇨🇩 ก" {
            for op in opportunities(text, Default::default()) {
                for seed in [op.state, op.after_lookahead] {
                    names.record(&text[op.byte..], seed, &mut data);
                    count += 1;
                }
            }
        }
    }
    fs::write("line.bin", data).unwrap();
    println!("line {count}");
    let mut data = vec![];
    for s in corpus {
        names.record(s, Default::default(), &mut data);
    }
    fs::write("line_corpus.bin", data).unwrap();
    println!("line_corpus {}", corpus.len());
    let mut props = vec![];
    for cp in 0..128 {
        let cls = line_break_class(char::from_u32(cp).unwrap());
        props.extend([cls as u8, mandatory(cls) as u8]);
    }
    fs::write("ascii.bin", props).unwrap();
    println!("ascii 128");
}
