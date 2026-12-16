use super::{k, written, Hooks, RowHooks};
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Reader {
    Single,
    Multi(usize),
    Either(usize),
    Absent,
    Mixed,
}
impl Reader {
    pub(super) fn parts(self) -> (u64, u64) {
        match self {
            Self::Single => (0, 0),
            Self::Multi(i) => (1, i as u64),
            Self::Either(i) => (2, i as u64),
            Self::Absent => (3, 0),
            Self::Mixed => (4, 0),
        }
    }
    pub(super) fn join(self, other: Self) -> Self {
        let (x, a) = self.parts();
        let (y, b) = other.parts();
        let result = k::web_control_reader_choose(x, a, y, b).unwrap();
        let index = if result & 256 == 0 { a } else { b } as usize;
        match result & 255 {
            0 => Self::Single,
            1 => Self::Multi(index),
            2 => Self::Either(index),
            3 => Self::Absent,
            4 => Self::Mixed,
            _ => unreachable!(),
        }
    }
    pub(super) fn input(self) -> Option<String> {
        let (tag, index) = self.parts();
        let s = written(|d| k::web_control_reader_value(tag, index, d));
        (!s.is_empty()).then_some(s)
    }
}
impl Hooks {
    pub(super) fn single_line(&self) -> bool {
        self.control_bit(1)
    }
    pub(crate) fn input_text(&self) -> bool {
        self.control_bit(2)
    }
    pub(crate) fn fresh_only(&mut self, known: bool, cold: super::ColdControls) {
        self.fresh_only = k::web_control_fresh(
            self.control_mask(),
            known as u8,
            cold.mounted as u8,
            cold.mounted_reader as u8,
        )
        .unwrap();
    }
    pub(crate) fn drops_controls(&self) -> bool {
        self.control_bit(8)
    }
    pub(super) fn text_activation(&self, adopting: bool) -> Result<String, String> {
        if !self.input_text() {
            return self.shared_activation(adopting);
        }
        Ok(written(|d| {
            k::web_control_text(self.control_mask(), adopting as u8, d)
        }))
    }
    pub(super) fn text_history(&self) -> String {
        written(|d| k::web_control_history(self.control_mask(), self.text_node.unwrap_or(0), d))
    }
    pub(super) fn text_rows(&self, hooks: &mut RowHooks) {
        self.text_k(hooks)
    }
}
