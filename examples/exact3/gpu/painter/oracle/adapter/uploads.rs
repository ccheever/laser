fn uploads(
    state: &mut EncodeState<'_>,
    replay: &Replay,
    atlas: &[u8],
    instances: &[u8],
    uniforms: &[u8],
) {
    let f = &mut *state.frame;
    let r = state.r;
    let pending = state.glyph_cache.take_uploads();
    let mut src = vec![
        state.slot,
        state.dim,
        replay.size.width,
        replay.size.height,
        atlas.len() as u32,
        instances.len() as u32,
        uniforms.len() as u32 / 512,
    ];
    for g in &pending {
        src.extend([g.format as u32, g.x, g.y, g.width, g.height]);
    }
    let mut dst = vec![0; 9 * (pending.len() + 5)];
    let n = gp_driver::gp_uploads(&src, &mut dst).unwrap();
    assert_ne!(n, 0);
    for v in dst[..n as usize].chunks_exact(9) {
        let range = v[1] as usize;
        let viewport = [v[6], v[7], 0, 0]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>();
        let data = match v[0] {
            0 => &atlas[range..range + v[2] as usize],
            1 => &pending[range].bytes,
            2 => instances,
            3 => &viewport,
            4 => uniforms,
            _ => unreachable!(),
        };
        assert_eq!(v[2] as usize, data.len());
        let bytes = append(f, data);
        let cmd = if v[0] < 2 {
            let rect = d::Rect {
                x: v[4],
                y: v[5],
                width: v[6],
                height: v[7],
            };
            Command::WriteTexture(r.h(v[3]), rect, bytes, v[8], 0)
        } else {
            Command::WriteBuffer {
                buffer: r.h(v[3]),
                offset: v[4].into(),
                bytes,
            }
        };
        f.commands.push(cmd);
    }
}
