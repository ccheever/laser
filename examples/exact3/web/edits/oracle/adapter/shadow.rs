// Consult the existing style registries only for loans requested by K.
fn shadow_colors(text: &str) -> bool {
    let mut spans = [0; 16];
    let n = web_edits::web_edits_shadow(text.as_bytes(), &mut spans).unwrap();
    let Ok(n) = usize::try_from(n) else {
        return false;
    };
    spans[..n].chunks_exact(2).all(|s| {
        let start = s[0] as usize;
        let token = &text[start..start + s[1] as usize];
        exact_kernel_style::ColorValue::parse_light_dark(token).is_some()
    })
}
