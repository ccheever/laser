#[cfg(not(exact_baked_shaders))]
pub(super) fn text<const ENABLED: bool>(text: &mut String) {
    let library = crate::text::shader!("sockets.wgsl");
    let mut a = vec![0; text.len() + 2048];
    let mut c = vec![0; a.len()];
    let mut dst = vec![0; a.len() * 4 + library.len()];
    let n = g3_native::g3_socket_shader(
        text.as_bytes(), library.as_bytes(), &mut dst, &mut a, &mut c
    ).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    *text = String::from_utf8(dst).unwrap();
}
