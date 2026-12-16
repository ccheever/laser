include!(env!("BINDINGS"));
use exact_plan::Plan;
use std::{env, fs, path::PathBuf};
fn message(code: u32) -> String {
    let mut b = [0; 128];
    let n = ffi::ah_message(code, &mut b).unwrap();
    String::from_utf8(b[..n as usize].to_vec()).unwrap()
}
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let android = env::var("CARGO_CFG_TARGET_OS")? == "android";
    let file = env::var_os("EXACT_ANDROID_PLAN");
    let dir = env::var_os("OUT_DIR");
    let mut stage = 0;
    let mut missing = 0;
    let mut data = Vec::new();
    let mut plan = None;
    let mut links = String::new();
    loop {
        stage = ffi::ah_step(
            stage,
            android,
            if stage == 6 {
                dir.is_some()
            } else {
                file.is_some()
            },
            true,
            missing,
        )
        .unwrap();
        match stage {
            0 => return Ok(()),
            1 => println!("cargo::rerun-if-env-changed=EXACT_ANDROID_PLAN"),
            2 => {
                let path = file.as_ref().unwrap().as_encoded_bytes();
                let name = if ffi::ah_watch(path).unwrap() {
                    std::str::from_utf8(path)?.into()
                } else {
                    message(12)
                };
                println!("cargo::rerun-if-changed={name}");
            }
            3 => data = fs::read(file.as_ref().unwrap())?,
            4 => {
                let mut dst = [0; 64];
                assert!(ffi::ah_digest(&data, &mut dst).unwrap());
                println!(
                    "cargo::rustc-env=EXACT_ANDROID_PLAN_SHA256={}",
                    std::str::from_utf8(&dst)?
                );
            }
            5 => {
                let p = Plan::decode(&data).map_err(|e| format!("{}{e}", message(13)))?;
                let nodes: Vec<_> = p.nodes.iter().map(|x| x.node_type).collect();
                missing = ffi::ah_missing(
                    p.resources.len() as u32,
                    p.fetches.len() as u32,
                    p.mutations.len() as u32,
                    &nodes,
                )
                .unwrap();
                plan = Some(p);
            }
            6 => {
                links = exact_core_link::emit(plan.as_ref().unwrap())
                    .map_err(|e| format!("{}{e}", message(14)))?
            }
            7 => fs::write(
                PathBuf::from(dir.as_ref().unwrap()).join("links.rs"),
                &links,
            )?,
            10 => return Err(message(missing).into()),
            code => return Err(message(code).into()),
        }
    }
}
