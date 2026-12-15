    use exact_gpu_device::{encode,decode};
    let payload=bytes.len().try_into().unwrap();
    let input=encode(&Frame{commands:draw_commands,bytes});
    let mut dst=vec![0;laser_k::idp_readback_size(input.len() as u64).unwrap() as usize];
    let target=laser_k::IdpTargetSpec{
        width:spec.width,height:spec.height,
        texture:u64::from(spec.texture.index)|(u64::from(spec.texture.generation)<<32),
        view:u64::from(spec.view.index)|(u64::from(spec.view.generation)<<32),
        readback:spec.readback_id
    };
    let used=laser_k::idp_build_id_readback_frame(&target,&input,payload,&mut dst).unwrap();
    decode(&dst[..used as usize]).expect("K device frame")
