use std::{fmt::Write, fs, path::Path};
fn name(i: u32, write: fn(u32, &mut [u8]) -> Result<u32, k::LaserError>) -> String {
    let mut b = [0; 32];
    let n = write(i, &mut b).unwrap();
    assert!(n > 0);
    std::str::from_utf8(&b[..n as usize]).unwrap().to_owned()
}
fn main() {
    let p = Path::new("overlay/game/3d/src");
    let passes = (0..3).map(|i| name(i, k::g3_sun_pass)).collect::<Vec<_>>();
    let entries = (0..2).map(|i| name(i, k::g3_sun_entry)).collect::<Vec<_>>();
    let bias = k::g3_sun_bias().unwrap();
    fs::write(p.join("sun_static.rs"),format!("pub const SHADOW_PASSES:[&str;3]={passes:?};\nconst ENTRIES:[&str;2]={entries:?};\npub(crate) const BIAS:(i32,f32)=({},f32::from_bits({}));\n",bias as i32,bias>>32)).unwrap();
    let mut constants = String::new();
    for (i, id) in [
        "DEFAULT_HIGH_FILTER_RADIUS",
        "MIN_FILTER_RADIUS",
        "MAX_FILTER_RADIUS",
        "HIGH_CASCADE_BLEND_FRAC",
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(
            constants,
            "pub const {id}:f32=f32::from_bits({});",
            k::g3_sun_constant(i as u32).unwrap()
        )
        .unwrap();
    }
    let n = k::g3_sun_core(false, &mut []).unwrap();
    let mut buf = vec![0; n as usize];
    assert_eq!(k::g3_sun_core(false, &mut buf).unwrap(), n);
    writeln!(
        constants,
        "#[cfg(not(exact_baked_shaders))] pub const SHADOW_HIGH_CORE_WGSL:&str={:?};",
        std::str::from_utf8(&buf).unwrap()
    )
    .unwrap();
    let n = k::g3_sun_core(true, &mut []).unwrap();
    assert_eq!(n, 0);
    writeln!(
        constants,
        "#[cfg(exact_baked_shaders)] pub const SHADOW_HIGH_CORE_WGSL:&str=\"\";"
    )
    .unwrap();
    fs::write(p.join("quality_static.rs"), constants).unwrap();
}
