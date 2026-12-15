fn aw_terminal(status:&host::Status, why:Refusal) {
    let mut effects=[0;3];
    let count=k::aw_run(4,false,&mut effects).unwrap();
    for &op in &effects[..count as usize] {
        match op {
            2=>status.refuse(why.clone()),
            3=>status.report_terminal_fault(&why.0),
            _=>unreachable!(),
        }
    }
}

#[cfg(target_vendor="apple")]
fn aw_caps(optional:bool)->exact_gpu_device::Capabilities {
    use exact_gpu_device::Capabilities as C;
    let mask=k::aw_caps(cfg!(target_abi="sim"),optional,
        C::BASE_INSTANCE.0.try_into().unwrap(),
        C::TEXTURE_COMPRESSION_ASTC.0.try_into().unwrap(),
        C::INDIRECT_FIRST_INSTANCE.0.try_into().unwrap()).unwrap();
    C(mask.into())
}

