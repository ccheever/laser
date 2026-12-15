fn target(
    p: &Plan,
    tag: u32,
    images: bool,
    tier: bool,
    native: bool,
    scene: bool,
    literal: bool,
) -> Result<String, String> {
    let bits = crate::bridge::ffi::cl_target(
        tag,
        images,
        tier,
        native,
        scene,
        literal,
        exact_core_plan::IMAGE_NODES,
    )
    .unwrap();
    let host = match bits & 3 {
        0 => None,
        1 => Some(AdmissionHost::Portable),
        2 => Some(AdmissionHost::UIKit),
        3 => Some(AdmissionHost::AppKit),
        _ => unreachable!(),
    };
    let cfg = host.map(|host| NativeTarget {
        host,
        scene_admission: (bits & 4 != 0).then_some(bits & 8 != 0),
    });
    emit_for(
        p,
        false,
        bits & 16 != 0,
        bits & 32 != 0,
        cfg,
        bits & 64 != 0,
        bits & 128 != 0,
    )
    .map(|v| v.0)
}

pub fn app_clipboard_writer(plan: &Plan, manifest: &std::path::Path) -> Result<bool, String> {
    use std::io::ErrorKind;
    let flags = crate::bridge::queries(plan);
    let path = manifest.to_string_lossy();
    let mut completion = 0;
    let mut bytes = Vec::new();
    let mut dst = vec![0; 128];
    loop {
        let reply = crate::bridge::ffi::cl_app_manifest(
            flags,
            completion,
            path.as_bytes(),
            &bytes,
            &mut dst,
        )
        .unwrap();
        match reply as u32 {
            0 => return Ok(false),
            1 => return Ok(true),
            2 => {
                (completion, bytes) = match std::fs::read(manifest) {
                    Ok(data) => (1, data),
                    Err(e) if e.kind() == ErrorKind::NotFound => (2, Vec::new()),
                    Err(e) => (3, e.to_string().into_bytes()),
                }
            }
            3 => {
                dst.truncate((reply >> 32) as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            4 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            _ => panic!("bad request"),
        }
    }
}
