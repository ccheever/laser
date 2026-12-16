    let (events, hashes, refs) = events(&frames);
    let mut links = vec![0; refs.len()];
    let missing = crate::ffi::gb_handles(&events, &mut links).unwrap();
    assert_ne!(missing, u32::MAX);
    let mut requested = Vec::new();
    for (i, &(frame, cmd)) in refs.iter().enumerate() {
        if missing as usize == i+1 {
            return Err(match cmd {
                Command::CreateComputePipeline(..) => "compute pipeline shader missing from recording",
                _ => "pipeline shader missing from recording",
            }.into());
        }
        if links[i] == u32::MAX { continue; }
        let Command::CreateBakedShaderModule(_, key, _) = refs[links[i] as usize].1 else { unreachable!() };
        let digest: [u8;32] = hashes[32*i..32*i+32].try_into().unwrap();
        match cmd {
            Command::CreateRenderPipeline(_, d) => {
                requested.push((*key, digest, Stages::Vertex, arena(frame, d.vertex_entry)?));
                if let Some(range) = d.fragment_entry {
                    requested.push((*key, digest, Stages::Fragment, arena(frame, range)?));
                }
            }
            Command::CreateComputePipeline(_, d) =>
                requested.push((*key, digest, Stages::Compute, arena(frame, d.entry)?)),
            _ => unreachable!(),
        }
    }
    let keys = sources.iter().flat_map(|s| s.key.0).collect::<Vec<_>>();
    let mut jobs = vec![0; 2*(sources.len()+links.len())];
    let result = crate::ffi::gb_variants(&keys, &hashes, &links, &mut jobs).unwrap();
    assert_ne!(result, u64::MAX);
    let mut metal_variants = Vec::new();
    for pair in jobs[..2*(result as u32 as usize)].chunks_exact(2) {
        let source = &sources[pair[0] as usize];
        let vertices = match refs.get(pair[1] as usize) {
            Some((_, Command::CreateRenderPipeline(_, d))) => d.vertices.as_slice(),
            _ => &[],
        };
        metal_variants.push(bake_metal(&source.wgsl, vertices, target, math_mode)?);
    }
    if result >> 32 != 0 {
