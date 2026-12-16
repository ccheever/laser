    #[cfg(debug_assertions)]
    let bypass = device.seed_bypass_indirect_clamp;
    #[cfg(not(debug_assertions))]
    let bypass = false;
    let (mut request, mut span) = (gm_resource_flight::GmRequest::default(), gm_resource_flight::GmIndirect::default());
    // A bypass or empty pass must not ask a prior scratch buffer for
    // its SDK length. K still receives the scan and decides the result.
    let cap = match (scan.draws, bypass) {
        (0, _) | (_, true) => 0,
        _ => transfers.indirect_scratch.last().map_or(0, |b| b.length()),
    };
    let mut status = gm_resource_flight::gm_flight_open(
        &mut scan, &mut request, &mut span, &mut transfers.indirect_batch,
        device.generation(), cap as u64, transfers.indirect_scratch.len() as u64, bypass,
    ).unwrap();
    if status == 3 {
        return Err(clamp_failure(true));
    }
    if status == 0 {
        return Ok(None);
    }
    let mut pass = [0; 6];
    let (mut pipeline, mut encoder) = (None, None);
    let mut error = None;
    while status == 1 {
        let mut reply = gm_resource_flight::GmCompletion {
            ticket: request.ticket, generation: request.generation, ..Default::default()
        };
        match request.operation {
            1793 => match device.indirect.acquire(&device.raw, request.first as usize, &mut device.count) {
                Ok(buf) => transfers.indirect_scratch.push(buf),
                Err(reason) => error = Some(reason),
            },
            1794 => {
                match device.indirect.pipeline(&device.raw, &mut device.count) {
                    Ok(p) => pipeline = Some(p.clone()),
                    Err(reason) => error = Some(reason),
                }
            }
            1795 => match scope.cmd.computeCommandEncoder() {
                None => error = Some(clamp_failure(false)),
                Some(raw) => {
                    encoder = Some(scope.open(raw));
                    device.count.encoders_opened(1);
                }
            },
            1796 | 1798 => {
                let enc = encoder.as_ref().unwrap();
                let mut packet = [0; 6];
                let n = gm_resource_effects::gm_flight_commands(request.operation == 1798, &mut packet).unwrap();
                for command in packet[..n as usize].chunks_exact(2) {
                    let arg = command[1] as usize;
                    match command[0] {
                        1 => enc.setComputePipelineState(pipeline.as_ref().unwrap()),
                        2 => {
                            let dst = &transfers.indirect_scratch[request.target as usize - 1];
                            ffi::compute_set_buffer(enc, arg, dst, request.second as usize);
                        }
                        3 => {
                            let r = Resources { live: &device.resources, staged };
                            ffi::compute_set_buffer(enc, arg, r.buffer(u32::try_from(pass[2]).unwrap()), pass[3] as usize);
                        }
                        4 => {
                            let params = ClampParams { dst_index: u32::try_from(pass[4]).unwrap(), max_indices: u32::try_from(pass[5]).unwrap() };
                            ffi::compute_set_bytes(enc, arg, &params);
                        }
                        5 => ffi::dispatch(enc, [arg as _, 1, 1], [1, 1, 1]),
                        _ => unreachable!(),
                    }
                }
            }
            1797 => {
                let (tag, index, wide, value) = match &commands[scan.position as usize] {
                    Command::SetIndexBuffer(_, format, _, size) => (16, 0, *format == IndexFormat::Uint32, *size),
                    Command::DrawIndexedIndirect(h, offset) => (22, h.index, false, *offset),
                    _ => (0, 0, false, 0),
                };
                reply.count = gm_resources::gm_indirect_step(&mut pass, tag, index, wide, value).unwrap() as u32;
            }
            1799 => {
                debug_assert_eq!(pass[0], scan.draws);
                encoder.take().unwrap().end();
            }
            _ => unreachable!(),
        }
        reply.status = error.is_some() as u32;
        status = gm_resource_flight::gm_flight_reply(
            &mut scan, &mut transfers.indirect_batch, &mut request, &reply, pass[0],
        ).unwrap();
        if status == 5 {
            // K asks for the same checked or wrapping increment as Rust.
            pass[0] = u64::from(overflow_boundary());
            status = 1;
        }
    }
    match status {
        0 => Ok(Some((span.buffer as usize - 1, span.base_offset as usize, scan.draws as usize))),
        2 => Err(error.unwrap()),
        _ => unreachable!("synchronous completion"),
    }
}
