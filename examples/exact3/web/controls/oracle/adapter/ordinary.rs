use super::{k, written, Hooks, RowHooks};
impl Hooks {
    pub(super) fn ordinary_activation(&self) -> Result<String, String> {
        Ok(written(|d| k::web_control_ordinary(self.control_mask(), d)))
    }
    pub(super) fn ordinary_bootstrap(&self, startup: bool) -> Result<String, String> {
        Ok(written(|d| {
            k::web_control_bootstrap(self.control_mask(), startup as u8, d)
        }))
    }
    pub(super) fn ordinary_rows(&self, retire: &str, conditional: bool) -> RowHooks {
        self.ordinary_k(retire, conditional)
    }
}
