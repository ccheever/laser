pub fn scene_headers(
    scene_admission: bool,
    vectors: bool,
    native_hints: bool,
    typography: bool,
    images: bool,
    tier2_text: bool,
) -> (&'static str, &'static str) {
    let index = crate::at_sources::at_scene_headers(
        scene_admission,
        vectors,
        native_hints,
        typography,
        images,
        tier2_text,
    )
    .expect("K scene selection");
    CATALOGUE[index as usize]
}
