use crate::work::Scan;
use engine_k as k;
#[cfg(test)]
use exact_text_tables::is_pi_or_pf;
use exact_text_tables::{
    east_asian_width, line_break_class, EastAsianWidth as Width, LineBreakClass as C,
};
use C::*;
include!("lb_classes.rs");

struct Ascii;
const ASCII_LINE_BREAK: Ascii = Ascii;
impl core::ops::Index<usize> for Ascii {
    type Output = C;
    fn index(&self, i: usize) -> &C {
        &CLASSES[k::tt_line_break_class(i.try_into().unwrap()).unwrap() as usize]
    }
}

pub fn mandatory(c: C) -> bool {
    k::te_mandatory(c as u32).unwrap()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Token {
    class: C,
    ch: char,
    zwj_end: bool,
}

fn raw(t: Option<Token>) -> k::TeToken {
    match t {
        None => k::TeToken {
            cls: u32::MAX,
            ..Default::default()
        },
        Some(t) => k::TeToken {
            byte: 0,
            cp: t.ch as u32,
            cls: t.class as u32,
            zwj_end: t.zwj_end as u8,
        },
    }
}
fn token(cls: u32, cp: u32, zwj: u8) -> Option<Token> {
    (cls != u32::MAX).then(|| Token {
        class: CLASSES[cls as usize],
        ch: char::from_u32(cp).unwrap(),
        zwj_end: zwj != 0,
    })
}

async fn tokens(
    text: &str,
    strict: impl Fn(usize) -> bool,
    work: &mut crate::work::Work,
) -> Vec<(usize, Token)> {
    let mut scan = Scan::begin(text, 4, &[], work.can_wait_for_shaping, work.steps);
    let mut result = Vec::new();
    let mut answer = false;
    loop {
        let status = scan.poll(answer, &mut result, |row| {
            let t = k::te_lb_unpack(row[1] as u32).unwrap();
            (row[0] as usize, token(t.cls, t.cp, t.zwj_end).unwrap())
        });
        work.steps = scan.steps();
        match status {
            0 => break,
            1 => crate::work::checkpoint().await,
            2 => answer = strict(scan.request()),
            e => panic!("token scan refused {e}"),
        }
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreakState {
    inner: k::TeBreakState,
    last: Option<Token>,
    before: Option<Token>,
}
impl Eq for BreakState {}
impl Default for BreakState {
    fn default() -> Self {
        Self::from(k::te_break_new().unwrap())
    }
}
impl From<k::TeBreakState> for BreakState {
    fn from(inner: k::TeBreakState) -> Self {
        Self {
            last: token(inner.last_cls, inner.last_cp, inner.last_zwj),
            before: token(inner.before_cls, inner.before_cp, inner.before_zwj),
            inner,
        }
    }
}
impl BreakState {
    fn push(&mut self, t: Token) {
        assert!(k::te_break_push(&mut self.inner, raw(Some(t))).unwrap());
        *self = Self::from(self.inner);
    }
    fn allows(self, right: Token, next: Option<Token>, after_next: Option<Token>) -> bool {
        k::te_break_allows(&self.inner, raw(Some(right)), raw(next), raw(after_next)).unwrap()
    }
    fn restore(history: &[u64]) -> Self {
        Self::from(
            k::te_lb_restore(history[0] as u32, history[1] as u32, history[2] as u32).unwrap(),
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Opportunity {
    pub byte: usize,
    pub forced: bool,
    pub after_lookahead: BreakState,
    pub state: BreakState,
}
pub fn opportunities(text: &str, state: BreakState) -> Vec<Opportunity> {
    let mut seed = [0; 3];
    assert!(k::te_lb_write(&state.inner, &mut seed, 0).unwrap());
    Scan::synchronous(text, 3, &seed, |row| Opportunity {
        byte: row[0] as usize,
        forced: row[1] != 0,
        state: BreakState::restore(&row[2..5]),
        after_lookahead: BreakState::restore(&row[5..8]),
    })
}
pub fn boundaries(text: &str) -> Vec<usize> {
    Scan::synchronous(text, 2, &[], |row| row[0] as usize)
}
