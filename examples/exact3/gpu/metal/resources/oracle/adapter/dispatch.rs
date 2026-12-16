    #[cfg(debug_assertions)]
    let bypass = device.seed_bypass_indirect_clamp;
    #[cfg(not(debug_assertions))]
    let bypass = false;
    let (mut request, mut span) = (gm_resources::GmRequest::default(), gm_resources::GmIndirect::default());
    let mut cursor = [0];
    let cap = transfers.indirect_scratch.last().map_or(0, |b| b.length());
    let mut status = gm_resources::gm_indirect_open(
        &mut request, &mut span, device.generation(), draw_count.try_into().unwrap(),
        commands.len().try_into().unwrap(), transfers.indirect_cursor as u64, cap as u64,
        transfers.indirect_scratch.len() as u64, bypass, &mut cursor,
    ).unwrap();
    if status == 0 {
        return Ok(None);
    }
    let mut pass = [0; 6];
    let (mut pipeline, mut encoder) = (None, None);
    let mut error = None;
    while status == 1 {
        let mut reply = gm_resources::GmCompletion {
            ticket: request.ticket, generation: request.generation, ..Default::default()
        };
        match request.operation {
            1793 => match device.indirect.acquire(&device.raw, request.first as usize, &mut device.count) {
                Ok(buf) => transfers.indirect_scratch.push(buf),
                Err(reason) => error = Some(reason),
            },
            1794 => {
                transfers.indirect_cursor = cursor[0] as usize;
                match device.indirect.pipeline(&device.raw, &mut device.count) {
                    Ok(p) => pipeline = Some(p.clone()),
                    Err(reason) => error = Some(reason),
                }
            }
            1795 => match scope.cmd.computeCommandEncoder() {
                None => error = Some("Metal indirect clamp compute encoder allocation failed".into()),
                Some(raw) => {
                    encoder = Some(scope.open(raw));
                    device.count.encoders_opened(1);
                }
            },
            1796 => {
                let enc = encoder.as_ref().unwrap();
                let dst = &transfers.indirect_scratch[request.target as usize - 1];
                enc.setComputePipelineState(pipeline.as_ref().unwrap());
                ffi::compute_set_buffer(enc, 1, dst, request.second as usize);
            }
            1797 => {
                let (tag, index, wide, value) = match &commands[request.start as usize] {
                    Command::SetIndexBuffer(_, format, _, size) => (16, 0, *format == IndexFormat::Uint32, *size),
                    Command::DrawIndexedIndirect(h, offset) => (22, h.index, false, *offset),
                    _ => (0, 0, false, 0),
                };
                reply.count = gm_resources::gm_indirect_step(&mut pass, tag, index, wide, value).unwrap() as u32;
            }
            1798 => {
                let r = Resources { live: &device.resources, staged };
                let enc = encoder.as_ref().unwrap();
                ffi::compute_set_buffer(enc, 0, r.buffer(pass[2] as u32), pass[3] as usize);
                let params = ClampParams { dst_index: pass[4] as u32, max_indices: pass[5] as u32 };
                ffi::compute_set_bytes(enc, 2, &params);
                ffi::dispatch(enc, [1, 1, 1], [1, 1, 1]);
            }
            1799 => {
                debug_assert_eq!(pass[0], span.count as u64);
                encoder.take().unwrap().end();
            }
            _ => unreachable!(),
        }
        reply.status = error.is_some() as u32;
        status = gm_resources::gm_indirect_reply(&mut request, &reply).unwrap();
    }
    match status {
        0 => Ok(Some((span.buffer as usize - 1, span.base_offset as usize, span.count as usize))),
        2 => Err(error.unwrap()),
        _ => unreachable!("synchronous completion"),
    }
}
