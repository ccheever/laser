// Stable Rust has no cfg(overflow_checks). On the rare overflow path,
// execute the same kind of operation under the caller's compilation flags.
// A checked caller unwinds here. A wrapping caller resumes in K.
fn asset_capacity(stride: u64, vertices: u32, indices: u32) -> k::RcAssetSize {
    let size = k::rc_asset_capacity(stride, vertices, indices, false).unwrap();
    if size.vertices == 0x100000001 {
        let _ = std::hint::black_box(u64::MAX) * 2;
        return k::rc_asset_capacity(stride, vertices, indices, true).unwrap();
    }
    size
}

fn publish_counters(
    uploaded: &mut u64,
    written: &mut u64,
    epoch: &mut u64,
    external: &mut bool,
    bytes: u64,
    write: bool,
    payload: bool,
) {
    let initial = [*uploaded, *written, *epoch, *external as u64];
    let mut state = initial;
    let ok = k::rc_asset_publish(&mut state, bytes, write, payload, false).unwrap();
    let mut commit = |s: [u64; 4]| {
        *uploaded = s[0];
        *written = s[1];
        *epoch = s[2];
        *external = s[3] != 0;
    };
    commit(state);
    if !ok {
        let _ = std::hint::black_box(u64::MAX) + 1;
        state = initial;
        assert!(k::rc_asset_publish(&mut state, bytes, write, payload, true).unwrap());
        commit(state);
    }
}

fn add_widths(stride: &mut [u64; 1], widths: &[u64]) {
    let initial = *stride;
    if !k::rc_asset_stride(stride, widths, false).unwrap() {
        let _ = std::hint::black_box(u64::MAX) + 1;
        *stride = initial;
        assert!(k::rc_asset_stride(stride, widths, true).unwrap());
    }
}
