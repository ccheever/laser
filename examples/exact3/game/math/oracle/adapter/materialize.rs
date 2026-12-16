// The four definitions and their composite share one K-built byte pool.
fn materialize(mut emit: impl FnMut(&str, &[u8])) {
    let mut pool = [0; 4096];
    let s = ffi::gm_shader_set(&mut pool).unwrap();
    for (name, span) in [
        ("mix", s.mix),
        ("sampling", s.sampling),
        ("ramp", s.ramp),
        ("pose", s.pose),
        ("track", s.track),
    ] {
        emit(name, &pool[span.start as usize..span.end as usize]);
    }
}
