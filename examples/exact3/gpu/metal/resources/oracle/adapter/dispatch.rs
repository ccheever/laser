    let mut pass = [0; 6];
    for cmd in commands {
        let (tag, index, wide, value) = match cmd {
            Command::SetIndexBuffer(_, format, _, size) => (16, 0, *format == IndexFormat::Uint32, *size),
            Command::DrawIndexedIndirect(h, offset) => (22, h.index, false, *offset),
            _ => (0, 0, false, 0),
        };
        if gm_resources::gm_indirect_step(&mut pass, tag, index, wide, value).unwrap() {
            let src = r.buffer(pass[2] as u32);
            ffi::compute_set_buffer(&enc, 0, src, pass[3] as usize);
            let params = ClampParams {
                dst_index: pass[4] as u32,
                max_indices: pass[5] as u32,
            };
            ffi::compute_set_bytes(&enc, 2, &params);
            ffi::dispatch(&enc, [1, 1, 1], [1, 1, 1]);
        }
    }
    debug_assert_eq!(pass[0] as usize, draw_count);
