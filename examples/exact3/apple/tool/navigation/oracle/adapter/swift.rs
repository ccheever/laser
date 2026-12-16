// A Rust caller sees the original panic text for each missing marker.
// The underlying K call publishes nothing on any negative return.
pub fn extract(kind: usize, source: &str) -> String {
    use super::k;
    let (call, first, last) = match kind {
        0 => (
            k::at_navigation_animation as fn(&[u8], &mut [u8]) -> Result<i64, k::ffi::LaserError>,
            "#if NAVIGATION || ALERTS animation helper block in Applier.swift",
            "closing #endif before SessionView in Applier.swift",
        ),
        1 => (
            k::at_navigation_departing as fn(&[u8], &mut [u8]) -> Result<i64, k::ffi::LaserError>,
            "clearDepartingLayers in Applier.swift",
            "end of NAVIGATION || ALERTS departing methods in Applier.swift",
        ),
        2 => (
            k::at_navigation_scene as fn(&[u8], &mut [u8]) -> Result<i64, k::ffi::LaserError>,
            "SceneContent in App.swift",
            "closing #endif for SceneContent",
        ),
        _ => unreachable!(),
    };
    let len = u32::try_from(source.len()).expect("source exceeds K slice");
    let mut out = vec![0; usize::try_from(len.saturating_add(128)).unwrap()];
    match call(source.as_bytes(), &mut out).expect("K extraction") {
        -1 => panic!("{first}"),
        -2 => panic!("{last}"),
        -3 => panic!("invalid UTF-8"),
        -4 => panic!("output exceeds K slice"),
        n => {
            out.truncate(usize::try_from(n).unwrap());
            String::from_utf8(out).unwrap()
        }
    }
}
