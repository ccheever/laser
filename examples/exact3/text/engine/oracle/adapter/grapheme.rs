use crate::work::{checkpoint, Scan, Work};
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
    Scan::synchronous(text, 1, &[]).offsets()
}

pub(crate) async fn boundary_steps(text: &str, _: usize, work: &mut Work) -> Vec<usize> {
    let mut scan = Scan::begin(text, 1, &[], work.can_wait_for_shaping, work.steps);
    loop {
        let status = scan.poll(false);
        work.steps = scan.steps();
        match status {
            0 => return scan.offsets(),
            1 => checkpoint().await,
            e => panic!("grapheme scan refused {e}"),
        }
    }
}
