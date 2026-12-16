    let desc = ffi::pipeline_descriptor()?;
    let mut stages = Vec::new();
    let mut depth = None;
    let mut position = [0];
    let mut action = 0;
    let enabled = d.depth.as_ref().is_some_and(|s| {
        gm_resources::gm_resources_depth(s.write, s.compare as u32).unwrap()
    });
    loop {
        action = gm_resource_plan::gm_resources_prepare(
            action, d.fragment_entry.is_some(), d.targets.len().try_into().unwrap(),
            d.depth.is_some(), enabled, &mut position,
        ).unwrap();
        match action {
            0 => break,
            1 | 2 => {
                let (stage, range) = match action {
                    1 => (Stages::Vertex, d.vertex_entry),
                    _ => (Stages::Fragment, d.fragment_entry.unwrap()),
                };
                let held = variant.stage(arena(frame, range)?, stage).ok_or("missing Metal stage map")?;
                let (slots, library) = (held.slots, &libraries[held.library]);
                if !gm_resource_plan::gm_resources_slots(
                    stage == Stages::Vertex,
                    slots.vertex_buffer_slots.len().try_into().unwrap(),
                    d.vertices.len().try_into().unwrap(),
                ).unwrap() {
                    return Err("Metal vertex slot map differs from the baked layout; fix: rebake the variant".into());
                }
                let function = library.newFunctionWithName(&*ffi::shader_name(&slots.entry_msl)?)
                    .ok_or("missing function in Metal library")?;
                match action {
                    1 => desc.setVertexFunction(Some(&function)),
                    _ => desc.setFragmentFunction(Some(&function)),
                }
                stages.push(slots.clone());
            }
            3 => desc.setRasterSampleCount(samples(d.samples)),
            4 => {
                let i = position[0] as usize;
                let t = &d.targets[i];
                let color = ffi::pipeline_color(&desc, i)?;
                color.setPixelFormat(pixel_format(t.format));
                color.setWriteMask(MTLColorWriteMask(gm_resources::gm_resources_mask(t.write_mask).unwrap() as usize));
                if let Some(b) = &t.blend {
                    color.setBlendingEnabled(true);
                    color.setSourceRGBBlendFactor(factor(b.color.src));
                    color.setDestinationRGBBlendFactor(factor(b.color.dst));
                    color.setRgbBlendOperation(blend_op(b.color.operation));
                    color.setSourceAlphaBlendFactor(factor(b.alpha.src));
                    color.setDestinationAlphaBlendFactor(factor(b.alpha.dst));
                    color.setAlphaBlendOperation(blend_op(b.alpha.operation));
                }
            }
            5 => desc.setDepthAttachmentPixelFormat(pixel_format(d.depth.as_ref().unwrap().format)),
            6 => {
                let state = d.depth.as_ref().unwrap();
                let ds = ffi::depth_descriptor()?;
                ds.setDepthCompareFunction(compare(state.compare));
                ds.setDepthWriteEnabled(state.write);
                count.allocations(1);
                depth = Some(device.newDepthStencilStateWithDescriptor(&ds)
                    .ok_or("Metal depth state allocation failed")?);
            }
            _ => unreachable!(),
        }
    }
