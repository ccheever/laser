// Materialize static shader strings before rustc needs the constants.
include!(concat!(env!("O"), "/native/math.rs"));
include!("materialize.rs");
fn main() {
    // The original declares static Told slots. Emit just the foreign
    // function pointers for the defaults selected by K at build time.
    let mut table = String::from("[");
    for tag in 0..ffi::gm_about(10, 0).unwrap().told {
        let info = ffi::gm_about(10, tag).unwrap();
        let default = if info.has_default {
            format!("Some(|w| default_bytes({tag}, w))")
        } else {
            "None".into()
        };
        table.push_str(&format!(
            "Told {{unit: \"\", default: {default}, about: || child_about({tag})}},"
        ));
    }
    table.push(']');
    std::fs::write("pose-fields.rs", table).unwrap();
    materialize(|name, bytes| std::fs::write(format!("{name}.wgsl"), bytes).unwrap());
}
