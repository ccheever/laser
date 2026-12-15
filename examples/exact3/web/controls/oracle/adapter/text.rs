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
    fn packed(self) -> u64 {
        match self {
            Self::Single => 0,
            Self::Multi(i) => (i as u64) << 8 | 1,
            Self::Either(i) => (i as u64) << 8 | 2,
            Self::Absent => 3,
            Self::Mixed => 4,
        }
    }
    pub(super) fn join(self, other: Self) -> Self {
        let result = k::web_control_reader_join(self.packed(), other.packed()).unwrap();
        match result & 255 {
            0 => Self::Single,
            1 => Self::Multi((result >> 8) as usize),
            2 => Self::Either((result >> 8) as usize),
            3 => Self::Absent,
            4 => Self::Mixed,
            _ => unreachable!(),
        }
    }
    pub(super) fn input(self) -> Option<String> {
        let s = written(|d| k::web_control_reader_input(self.packed(), d));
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
