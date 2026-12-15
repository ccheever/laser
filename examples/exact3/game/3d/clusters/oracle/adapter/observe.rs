// Test-only observer. Runs after K returns successfully. A single
// process writes a stream in the same order as calls for each view.
use std::sync::atomic::{AtomicU32, Ordering};
static NEXT_VIEW: AtomicU32 = AtomicU32::new(1);
fn record(words: &[u32]) {
    use std::io::Write;
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let Some(path) = std::env::var_os("G3_GRID_TRACE") else {
        return;
    };
    let mut row = Vec::with_capacity((words.len() + 1) * 4);
    row.extend((words.len() as u32).to_le_bytes());
    row.extend(words.iter().flat_map(|w| w.to_le_bytes()));
    let _guard = LOCK.lock().unwrap();
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap()
        .write_all(&row)
        .unwrap();
}
impl Grid {
    fn observe(&self, at: &FrameAt, splits: [f32; 4], force: bool, w: &k::G3ClusterWork) {
        if std::env::var_os("G3_GRID_TRACE").is_none() {
            return;
        }
        let mut row = vec![self.id, force as u32, self.lights.len() as u32];
        row.extend(camera(at));
        row.extend(splits.map(f32::to_bits));
        row.extend(&self.lights);
        row.extend(
            [
                w.visited,
                w.reached,
                w.written,
                w.bytes,
                w.candidates,
                w.allocations,
                w.writes,
            ]
            .map(|v| u32::try_from(v).unwrap()),
        );
        row.extend(&self.runs[..2 + self.runs[0] as usize * 3]);
        row.extend(&self.data[..w.bytes as usize / 4]);
        record(&row);
    }
}
impl Drop for Grid {
    fn drop(&mut self) {
        record(&[self.id]);
    }
}
fn observe_nearest(at: &FrameAt, flat: &[u32], permutation: &[u32]) {
    if std::env::var_os("G3_GRID_TRACE").is_none() {
        return;
    }
    let mut row = vec![0, flat.len() as u32];
    row.extend(camera(at));
    row.extend(flat);
    row.extend(permutation);
    record(&row);
}
