pub fn trial() -> Vec<u8> {
    mock_android_bridge_roundtrips_exsl_exog_and_exgl_v3_with_memo_cache();
    seeded_malformed_exsl_and_exog_packets_fail_closed();
    fallback_shapes_and_rasterizes_both_alpha_text_and_rgba_emoji_badges();
    let mut engine = OsGlyphEngine::new_fallback();
    encode_exgl_v3(&engine.shape_banner_doc(&[("Hello", 14., false, u32::MAX, 0)], 3.))
}
