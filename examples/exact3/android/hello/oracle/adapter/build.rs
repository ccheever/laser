include!(env!("BINDINGS"));
use exact_plan::Plan;
use std::{env, fs, path::PathBuf};

pub fn line(code: u32, payload: &[u8]) -> String {
    let mut buf = vec![0; 128];
    let n = ffi::ah_line(code, payload, &mut buf).unwrap();
    if n > buf.len() as u64 {
        buf.resize(n.try_into().unwrap(), 0);
        assert_eq!(ffi::ah_line(code, payload, &mut buf).unwrap(), n);
    }
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let target = env::var("CARGO_CFG_TARGET_OS")?;
    let file = env::var_os("EXACT_ANDROID_PLAN");
    let dir = env::var_os("OUT_DIR");
    let mut stage = 0;
    let mut missing = 0;
    let mut data = Vec::new();
    let mut plan = None;
    let mut links = String::new();
    loop {
        stage = ffi::ah_request(
            stage,
            target.as_bytes(),
            file.is_some(),
            dir.is_some(),
            missing,
        )
        .unwrap();
        match stage {
            0 => return Ok(()),
            1 => println!("{}", line(stage, &[])),
            2 => println!("{}", line(stage, file.as_ref().unwrap().as_encoded_bytes())),
            3 => data = fs::read(file.as_ref().unwrap())?,
            4 => println!("{}", line(stage, &data)),
            5 => {
                let p = Plan::decode(&data).map_err(|e| line(13, e.to_string().as_bytes()))?;
                let nodes: Vec<_> = p.nodes.iter().map(|x| x.node_type).collect();
                missing = ffi::ah_missing(
                    p.resources.len().try_into().unwrap(),
                    p.fetches.len().try_into().unwrap(),
                    p.mutations.len().try_into().unwrap(),
                    &nodes,
                )
                .unwrap();
                plan = Some(p);
            }
            6 => {
                links = exact_core_link::emit(plan.as_ref().unwrap())
                    .map_err(|e| line(14, e.to_string().as_bytes()))?
            }
            7 => fs::write(
                PathBuf::from(dir.as_ref().unwrap()).join(line(stage, &[])),
                &links,
            )?,
            10 => return Err(line(20 + missing, &[]).into()),
            code => return Err(line(code, &[]).into()),
        }
    }
}
