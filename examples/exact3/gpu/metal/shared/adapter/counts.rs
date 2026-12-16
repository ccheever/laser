#[cfg(debug_assertions)]
pub type MetalCounters = gm_counts::GmCounters;
#[cfg(debug_assertions)]
impl Eq for gm_counts::GmCounters {}

#[cfg(not(debug_assertions))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MetalCounters {}

impl MetalCounters {
    #[cfg(debug_assertions)]
    fn since(self, before: Self) -> Self {
        let mut delta = Self::default();
        gm_counts::gm_counts_since(&mut delta, &self, &before).unwrap();
        delta
    }
    fn command_buffers_created(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 0, _amount).unwrap();
    }
    fn command_buffers_committed(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 1, _amount).unwrap();
    }
    fn encoders_opened(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 2, _amount).unwrap();
    }
    fn draws(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 3, _amount).unwrap();
    }
    fn bind_group_lookups(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 4, _amount).unwrap();
    }
    fn pipeline_sets(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 5, _amount).unwrap();
    }
    fn resource_binds(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 6, _amount).unwrap();
    }
    fn size_uploads(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 7, _amount).unwrap();
    }
    fn allocations(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 8, _amount).unwrap();
    }
    fn staging_allocations(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 9, _amount).unwrap();
    }
    fn upload_bytes_logical(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 10, _amount).unwrap();
    }
    fn pipelines_created(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 11, _amount).unwrap();
    }
    fn libraries_loaded(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 12, _amount).unwrap();
    }
    fn presents(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 13, _amount).unwrap();
    }
    fn presents_skipped(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 14, _amount).unwrap();
    }
    fn present_scan_commands(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 15, _amount).unwrap();
    }
    fn events_signaled(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 16, _amount).unwrap();
    }
    fn objects_retired(&mut self, _amount: u64) {
        #[cfg(debug_assertions)]
        gm_counts::gm_counts_add(self, 17, _amount).unwrap();
    }
}
