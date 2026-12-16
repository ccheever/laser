fn metal_plan(vendor: &str, os: &str, abi: &str, env: &str) -> String {
    let mut output = [0; 128];
    let size = gm_sdk::gm_native_sdk(
        vendor.as_bytes(),
        os.as_bytes(),
        abi.as_bytes(),
        env.as_bytes(),
        &mut output,
    )
    .unwrap() as usize;
    match size {
        0 => String::new(),
        1 => panic!("no admitted minimum for {os}"),
        _ => std::str::from_utf8(&output[..size]).unwrap().to_owned(),
    }
}
