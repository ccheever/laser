
fn record_poses(sim: &Sim, tick: u32, poses: &[(u32, [u32; 10])]) {
    use std::io::Write;
    let mut trace = std::io::BufWriter::new(std::fs::File::create(format!("poses-{tick}.bin")).unwrap());
    let w = sim.world();
    let mut rows = poses.iter();
    for (e, t) in w.query::<&Transform>().iter() {
        let (key, result) = rows.next().unwrap();
        assert_eq!(*key, e.index);
        let (a, b, c) = (t.0.translation, t.0.rotation, t.0.scale);
        let local = [a.x, a.y, a.z, b.x, b.y, b.z, b.w, c.x, c.y, c.z].map(f32::to_bits);
        let parent = w.parent(e);
        let meta = [e.index, e.generation, parent.map_or(0, |p| p.index+1), parent.map_or(0, |p| p.generation)];
        for word in meta.iter().chain(&local).chain(result) {
            trace.write_all(&word.to_le_bytes()).unwrap();
        }
    }
    assert!(rows.next().is_none());
    trace.flush().unwrap();
}
