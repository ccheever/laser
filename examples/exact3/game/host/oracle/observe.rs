// Only records arguments. The second pass gets answers from the original rlib.
pub fn gh_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
pub fn gh_input(id: u64, op: u8, a: u64, b: u64, c: u64, bytes: &[u8]) {
    use std::io::Write;
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("GH_INPUT").unwrap())
        .unwrap();
    let key = format!("{}:{name}:{id}", std::process::id());
    file.write_all(&(key.len() as u32).to_le_bytes()).unwrap();
    file.write_all(key.as_bytes()).unwrap();
    file.write_all(&[op]).unwrap();
    for x in [a, b, c] {
        file.write_all(&x.to_le_bytes()).unwrap();
    }
    file.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
    file.write_all(bytes).unwrap();
}
fn gh_view(tier: u64, v: ViewFacts) {
    let bytes: Vec<_> = v
        .points
        .into_iter()
        .chain([v.scale])
        .chain(v.safe)
        .flat_map(f32::to_le_bytes)
        .collect();
    gh_input(0, 14, tier, 0, 0, &bytes);
}
