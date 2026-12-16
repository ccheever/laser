{
    let target=laser_k::IdpTargetSpec{
        width:spec.width,height:spec.height,
        texture:u64::from(spec.texture.index)|(u64::from(spec.texture.generation)<<32),
        view:u64::from(spec.view.index)|(u64::from(spec.view.generation)<<32),
        readback:spec.readback_id
    };
    let mut wire=[0;170];
    let layout=laser_k::idp_envelope(&target,&mut wire).unwrap();
    let Frame{mut commands,..}=exact_gpu_device::decode(&wire[..layout.used as usize]).expect("K Device commands");
    let at=layout.insert as usize;
    commands.splice(at..at,draw_commands);
    Frame{commands,bytes}
}
