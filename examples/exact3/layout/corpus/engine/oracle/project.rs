fn project(
    emitted: &[Emitted],
    inline: &[bool],
    text: Vec<Option<Vec<[i32; 4]>>>,
    glyphless: &[bool],
    columns: bool,
) -> Result<Reading, String> {
    let (e, m, t) = lc_pack(emitted, inline, &text, glyphless);
    let mut dst = vec![0; 2 + 17 * inline.len() + t.len() + 8 * emitted.len()];
    let n = crate::lc::lc_engine_project(
        &e,
        &m,
        &t,
        columns,
        &mut vec![0; 4 * emitted.len()],
        &mut vec![0; 3 * inline.len() + emitted.len()],
        &mut dst,
    )
    .unwrap();
    let (node, at) = (dst[0] as u32 as usize, dst[1] as u32 as usize);
    match n {
        -3 => return Err(format!("a fragment names box {node} of {at}")),
        -4 => return Err(format!("box {node}: two pieces publish index {at}")),
        -5 => return Ok(Reading::Fragments { node, count: at }),
        -6 => return Err(format!("box {node}: no piece publishes index {at}")),
        _ => assert!(n > 0, "K projection failed {n}"),
    }
    dst.truncate(n as usize);
    let mut frames = Vec::new();
    for row in dst[1..1 + 17 * node].chunks_exact(17) {
        let list = |i: usize, mask| {
            (row[0] & mask != 0).then(|| {
                let start = row[i] as u32 as usize;
                dst[start..start + 4 * row[i + 1] as usize]
                    .chunks_exact(4)
                    .map(|v| v.try_into().unwrap())
                    .collect()
            })
        };
        frames.push((row[0] != 0).then(|| Frame {
            rect: row[1..5].try_into().unwrap(),
            scroll: row[5..7].try_into().unwrap(),
            port: (row[0] & 2 != 0).then(|| row[7..11].try_into().unwrap()),
            text: list(11, 4),
            pieces: list(13, 8),
            fragments: list(15, 16),
        }));
    }
    Ok(Reading::Frames(frames))
}
