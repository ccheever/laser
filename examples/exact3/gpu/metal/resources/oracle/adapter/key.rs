fn ordered_key(seal: &[u8; 32], vertex: &[u8], fragment: Option<&[u8]>, samples: u64,
               depth: Option<u64>, targets: &[gm_resource_registry::GmTargetKey]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut append = |phase, first, last, name: &[u8], rows: &[gm_resource_registry::GmTargetKey]| {
        let mut window = [0; 2082];
        let n = gm_resource_registry::gm_resources_key_part(
            phase, first, last, fragment.is_some(), seal, name, samples, depth.is_some(),
            depth.unwrap_or_default(), rows, &mut window,
        ).unwrap();
        bytes.extend_from_slice(&window[..n as usize]);
    };
    for (phase, name) in [Some(vertex), fragment].into_iter().enumerate() {
        if let Some(name) = name {
            let count = name.len().div_ceil(1024).max(1);
            for i in 0..count {
                let part = &name[i*1024..];
                append(phase as u32, i == 0, i+1 == count, &part[..part.len().min(1024)], &[]);
            }
        }
    }
    let count = targets.len().div_ceil(16).max(1);
    for i in 0..count {
        let part = &targets[i*16..];
        append(2, i == 0, i+1 == count, &[], &part[..part.len().min(16)]);
    }
    bytes
}
