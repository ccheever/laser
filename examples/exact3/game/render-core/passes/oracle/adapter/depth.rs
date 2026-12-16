    let mut targets = [0; 64];
    for (dst, tile) in targets.iter_mut().zip(crate::depth_fit::read_tiles(&raw_tiles)) {
        *dst = tile.target as u32;
    }
    let mut steps = [0; 68];
    let result = k::rc_phases_plan(
        count as u32,
        non_tiled as u32,
        merge,
        &targets[..raw_tiles[0] as usize],
        clear_every_tile,
        &mut steps,
    ).unwrap();
    assert!(result < 0xfffffffe);
    let mut merged = passes[..scene].to_vec();
    for &step in &steps[..(result & 255) as usize] {
        let i = (step & 3) as usize;
        let name = depth.names[i];
        let size = depth.sizes[i];
        let clear = step & 4 != 0;
        merged.push(match step >> 3 {
            0 => ScheduledPass::fitted_pass(name, size, cameras[i].unwrap(), None, clear),
            65 => ScheduledPass::depth_only().named(name).target(PassTarget::Depth(name, size))
                .clear(None, clear).clear_only(),
            tile => {
                let t = crate::depth_fit::read_tiles(&raw_tiles).nth(tile as usize - 1).unwrap();
                ScheduledPass::fitted_pass(name, size, t.camera, Some(t.rect), clear)
            }
        });
    }
    let reads = &depth.names[(result >> 8) as usize..];
