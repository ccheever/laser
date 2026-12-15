pub(crate) fn load_clamp_pipeline(
    device: &ProtocolObject<dyn MTLDevice>,
    metallib: &[u8],
    function_name: &str,
) -> Result<Obj<dyn MTLComputePipelineState>, String> {
    let data = dispatch2::DispatchData::from_bytes(metallib);
    let (mut library, mut name, mut function, mut pipeline) = (None, None, None, None);
    let mut stage = 0;
    loop {
        let success = match stage {
            0 => library
                .insert(device.newLibraryWithData_error(&data))
                .is_ok(),
            1 => name.insert(shader_name(function_name)).is_ok(),
            2 => {
                function = library
                    .as_ref()
                    .unwrap()
                    .as_ref()
                    .ok()
                    .unwrap()
                    .newFunctionWithName(name.as_ref().unwrap().as_ref().ok().unwrap());
                function.is_some()
            }
            3 => pipeline
                .insert(compute_pipeline(device, function.as_ref().unwrap()))
                .is_ok(),
            4 | 8 => return pipeline.unwrap(),
            5 => {
                return Err(format!(
                    "Metal indirect clamp library: {}",
                    error_text(library.unwrap().err().as_deref())
                ));
            }
            6 => return Err(name.unwrap().err().unwrap().into()),
            7 => return Err("missing indirect clamp function in Metal library".into()),
            _ => unreachable!("invalid pipeline request"),
        };
        stage = gm_draw::gm_native_clamp(stage, success).unwrap();
    }
}
