use crate::work::{checkpoint, Work};
use engine_k as k;
#[cfg(test)]
use exact_text_tables::{
    grapheme_break_class, indic_conjunct_break, is_extended_pictographic, GraphemeBreakClass as G,
    IndicConjunctBreak as I,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphemeState(k::TeGraphemeState);
impl Eq for GraphemeState {}
impl Default for GraphemeState {
    fn default() -> Self {
        Self(k::te_grapheme_new().unwrap())
    }
}
impl GraphemeState {
    pub fn advance(&mut self, ch: char) -> bool {
        k::te_grapheme_advance(&mut self.0, ch as u32).unwrap()
    }
}

pub fn boundaries(text: &str) -> Vec<usize> {
    let mut dst = vec![0; text.len() + 1];
    let n = k::te_grapheme_boundaries(text.as_bytes(), &mut dst).unwrap();
    dst[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&x| x as usize)
        .collect()
}

pub(crate) async fn boundary_steps(text: &str, _: usize, work: &mut Work) -> Vec<usize> {
    let mut dst = vec![0; text.len() + 1];
    let mut state = k::te_grapheme_new().unwrap();
    let mut cursor = k::te_grapheme_start(text.as_bytes()).unwrap();
    loop {
        let mut w = work.loan();
        let n = k::te_grapheme_step(text.as_bytes(), &mut cursor, &mut state, &mut w, &mut dst)
            .unwrap();
        work.steps = w.steps;
        if n != 0 {
            return dst[..usize::try_from(n).unwrap()]
                .iter()
                .map(|&x| x as usize)
                .collect();
        }
        checkpoint().await;
    }
}
