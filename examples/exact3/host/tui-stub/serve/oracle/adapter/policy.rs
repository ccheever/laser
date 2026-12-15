pub(super) struct SecurityPolicy {
    pub(super) table: Vec<u8>,
}
impl SecurityPolicy {
    fn has(&self, origin: bool, header: Option<&str>) -> bool {
        crate::tui_abi::ffi::tui_policy_has(
            &self.table,
            origin,
            header.is_some(),
            header.unwrap_or_default().as_bytes(),
        )
        .unwrap()
    }
    pub(super) fn host_allowed(&self, header: Option<&str>) -> bool {
        self.has(false, header)
    }
    pub(super) fn ws_origin_allowed(&self, header: Option<&str>) -> bool {
        self.has(true, header)
    }
}
