// Observe the call into lib.rs, including configuration fields that do
// not affect the rendered bytes for a particular application.
use exact_core_plan::AdmissionHost;
use exact_plan::Plan;
#[allow(dead_code)]
mod native {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-link/src/native.rs"
    ));
}
fn emit_for(
    _: &Plan,
    terminal: bool,
    images: bool,
    tier: bool,
    target: Option<native::NativeTarget>,
    literal: bool,
    development: bool,
) -> Result<(String, bool), String> {
    assert!(!terminal);
    let mut bits = (images as u32) * 16
        + (tier as u32) * 32
        + (literal as u32) * 64
        + (development as u32) * 128;
    if let Some(t) = target {
        bits += match t.host {
            AdmissionHost::Portable => 1,
            AdmissionHost::UIKit => 2,
            AdmissionHost::AppKit => 3,
            _ => unreachable!(),
        };
        if let Some(scene) = t.scene_admission {
            bits += 4 + (scene as u32) * 8;
        }
    }
    Ok((bits.to_string(), false))
}
pub fn cases() {
    use native::*;
    let p = &Plan::default();
    for tag in 0..7 {
        for i in 0..(if tag == 1 {
            32
        } else if tag == 6 {
            4
        } else {
            16
        }) {
            let (a, b, c, d, e) = (i & 1 != 0, i & 2 != 0, i & 4 != 0, i & 8 != 0, i & 16 != 0);
            let result = match tag {
                0 => emit_native(p, a, b, c, d),
                1 => emit_native_with_colours(p, a, b, c, d, e),
                2 => emit_uikit(p, a, b, c, d),
                3 => emit_uikit_development(p, a, b, c, d),
                4 => emit_appkit(p, a, b, c, d),
                5 => emit_appkit_development(p, a, b, c, d),
                _ => emit_module_development(p, a, b),
            }
            .unwrap()
            .parse::<u32>()
            .unwrap();
            println!(
                "{}",
                serde_json::json!([
                    "targets",
                    tag,
                    [a, b, c, d, e, exact_core_plan::IMAGE_NODES],
                    result
                ])
            );
        }
    }
}
