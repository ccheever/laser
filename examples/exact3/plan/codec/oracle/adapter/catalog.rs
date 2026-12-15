use super::Schema;
use plan_codec_k::ffi;
use std::fmt::Write as _;

// Only the const items need host syntax. The two functions dispatch
// through the generated K bindings even in an ordinary Rust caller.
pub(super) fn write_table_ids(w: &mut String, _: &Schema, _: &[u64]) {
    let mut constants = [0; 17];
    let count = ffi::plan_adapter_catalog(&mut constants).unwrap();
    assert!(count > 0);
    for ((name, ty), value) in [
        ("MAX_TABLE_ROWS", "u32"),
        ("HEADER_EXT_FEATURES", "u8"),
        ("HEADER_COMPILER_IDENTITY", "u8"),
    ]
    .into_iter()
    .zip(constants)
    {
        writeln!(w, "/// Format-7 {name}.\npub const {name}: {ty} = {value};").unwrap();
    }
    writeln!(w, "/// Format-7 tables.\npub mod table_id {{").unwrap();
    writeln!(
        w,
        "/// Number of tables.\npub const COUNT: usize = {count};"
    )
    .unwrap();
    let mut names = String::new();
    for id in 0..count {
        let mut buf = [0; 255];
        let n = ffi::plan_table_name(id, &mut buf).unwrap() as usize;
        assert!(n > 0);
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        let symbol = name.to_ascii_uppercase();
        writeln!(w, "/// {name} table.\npub const {symbol}: u8 = {id};").unwrap();
        writeln!(names, "b{name:?} => {name:?},").unwrap();
    }
    for (name, pair) in [
        "BASE",
        "COMPONENT",
        "FRAMES",
        "PAGINATED",
        "CORE",
        "OPTIONAL",
        "ALL",
    ]
    .into_iter()
    .zip(constants[3..].chunks_exact(2))
    {
        let mask = u128::from(pair[0]) | (u128::from(pair[1]) << 64);
        writeln!(
            w,
            "/// {name} admission mask.\npub const {name}_MASK: u128 = {mask};"
        )
        .unwrap();
    }
    w.push_str(
        r#"
    /// Digest for the specified table.
    pub fn table_digest(id: u8) -> u64 {
        plan_codec_k::ffi::plan_codec_table_digest(id.into()).unwrap()
    }
    /// Name for the specified table.
    pub fn name(id: u8) -> &'static str {
        let mut buf = [0; 255];
        let n = plan_codec_k::ffi::plan_table_name(id.into(), &mut buf).unwrap() as usize;
        // Intern the bytes that K selected as a static string.
        match &buf[..n] {
            b"unknown" => "unknown",
"#,
    );
    w.push_str(&names);
    w.push_str("_ => unreachable!(),\n}\n}\n}\n");
}
