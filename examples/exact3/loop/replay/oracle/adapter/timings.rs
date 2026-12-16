#[derive(Default)]
pub(crate) struct Timings {
    bytes: Vec<u8>,
    rows: Vec<u64>,
    slots: Vec<u64>,
    readings: Vec<Timing>,
}
