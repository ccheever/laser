pub fn sha256_b64(bytes: &[u8]) -> String {
    if bytes.len() > u32::MAX as usize {
        return hash_windows(bytes, 1 << 20);
    }
    let mut hash = [0; 44];
    assert_eq!(surfaces::web_sha256_b64(bytes, &mut hash).unwrap(), 44);
    String::from_utf8(hash.to_vec()).unwrap()
}
pub fn emit_streaming_document_head(
    cfg: &StreamingHeadConfig,
) -> Result<StreamingHeadOutput, CspError> {
    let mut fields = vec![
        &cfg.stream_script_src[..],
        cfg.inline_css.as_deref().unwrap_or_default(),
    ];
    for (key, (url, digest)) in &cfg.import_map {
        fields.extend([&key[..], url, digest]);
    }
    let fields = fields.into_iter().map(str::as_bytes)
        .chain(cfg.frame_origins.iter().map(|origin| super::probe_bytes(origin)));
    // Fields beyond one packed slice go to K in windows.
    if fields.clone().map(<[u8]>::len).fold(0usize, usize::saturating_add) > u32::MAX as usize - 1024 {
        return head_windows(cfg, 1 << 20);
    }
    let (mut store, mut rows) = (Vec::new(), Vec::new());
    for field in fields {
        super::span(&mut store, &mut rows, field);
    }
    let mut capacity = store.len() + 1024;
    loop {
        let mut dst = vec![0; capacity];
        let mut ends = [0; 4];
        let n = surfaces::web_emit_streaming_document_head(
            &store,
            &rows,
            cfg.import_map.len().try_into().unwrap(),
            cfg.inline_css.is_some() as u32,
            &mut vec![0; capacity],
            &mut vec![0; rows.len()],
            &mut dst,
            &mut ends,
        )
        .unwrap();
        match n {
            -1 => {
                let next = capacity.saturating_mul(2).min(u32::MAX as usize);
                if next == capacity {
                    return head_windows(cfg, 1 << 20);
                }
                capacity = next;
                continue;
            }
            -4 => return Err(CspError::InvalidDigest),
            -5 => return Err(CspError::InvalidFrameOrigin),
            _ => assert_eq!(n, i64::from(ends[3])),
        }
        let mut start = 0;
        let [head_html, csp_header, import_map_sha256, stream_script_sri] = ends.map(|end| {
            let field = String::from_utf8(dst[start..end as usize].to_vec()).unwrap();
            start = end as usize;
            field
        });
        return Ok(StreamingHeadOutput {
            head_html,
            csp_header,
            import_map_sha256,
            stream_script_sri,
        });
    }
}
// K names the field and offset of each window it reads and the output
// each written part belongs to. The host only lends bytes and appends.
pub(crate) fn head_windows(
    cfg: &StreamingHeadConfig,
    window: usize,
) -> Result<StreamingHeadOutput, CspError> {
    let mut fields = vec![
        cfg.stream_script_src.as_bytes(),
        cfg.inline_css.as_deref().unwrap_or_default().as_bytes(),
    ];
    for (key, (url, digest)) in &cfg.import_map {
        fields.extend([key.as_bytes(), url.as_bytes(), digest.as_bytes()]);
    }
    for origin in &cfg.frame_origins {
        fields.push(super::probe_bytes(origin));
    }
    let window = window.max(surfaces::web_surfaces_head_part().unwrap() as usize);
    let lend = |field: u64, offset: u64| match usize::try_from(field).ok().and_then(|f| fields.get(f)) {
        None => (&[][..], true),
        Some(bytes) => {
            let start = usize::try_from(offset).unwrap().min(bytes.len());
            let end = start.saturating_add(window).min(bytes.len());
            (&bytes[start..end], end == bytes.len())
        }
    };
    let mut state = [0u64; 32];
    let (mut hold, mut work, mut dst) = (vec![0; 256], vec![0; 6 * window + 4096], vec![0; 6 * window + 4096]);
    let status = surfaces::web_surfaces_head_start(
        cfg.import_map.len() as u64,
        cfg.frame_origins.len() as u64,
        cfg.inline_css.is_some() as u8,
        &mut state,
    )
    .unwrap();
    assert_eq!(status, 0);
    let mut outputs: [Vec<u8>; 4] = Default::default();
    while surfaces::web_surfaces_head_finished(&state).unwrap() == 0 {
        let (a, a_end) = lend(state[1], state[2]);
        let (b, b_end) = lend(state[3], state[4]);
        let n = surfaces::web_surfaces_head_step(
            a, b, a_end as u8 | (b_end as u8) << 1, &mut state, &mut hold, &mut work, &mut dst,
        )
        .unwrap();
        match n {
            -5 => return Err(CspError::InvalidFrameOrigin),
            n if n < 0 => panic!("unexpected head status {n}"),
            n => outputs[state[5] as usize].extend_from_slice(&dst[..n as usize]),
        }
    }
    let [head_html, csp_header, import_map_sha256, stream_script_sri] =
        outputs.map(|bytes| String::from_utf8(bytes).unwrap());
    Ok(StreamingHeadOutput {
        head_html,
        csp_header,
        import_map_sha256,
        stream_script_sri,
    })
}

pub fn emit_deferred_slot_template(
    slot_id: &str,
    inner_html: &str,
) -> Result<String, &'static str> {
    if slot_id.len() + inner_html.len() + 40 > u32::MAX as usize {
        return template_windows(slot_id, inner_html, 1 << 20);
    }
    let mut dst = vec![0; slot_id.len() + inner_html.len() + 40];
    let n = surfaces::web_emit_deferred_slot_template(
        slot_id.as_bytes(),
        inner_html.as_bytes(),
        &mut dst,
    )
    .unwrap();
    if n < 0 {
        return Err(template_error(n));
    }
    dst.truncate(n.try_into().unwrap());
    Ok(String::from_utf8(dst).unwrap())
}

fn hash_windows(bytes: &[u8], window: usize) -> String {
    let mut state = [0; 8];
    let mut hash = [0; 44];
    let mut at = 0;
    loop {
        let end = (at + window).min(bytes.len());
        let last = end == bytes.len();
        let n = surfaces::web_surfaces_sha_part(
            &bytes[at..end], at as u64, last as u8, &mut state, &mut hash,
        ).unwrap();
        if last {
            assert_eq!(n, 44);
            return String::from_utf8(hash.to_vec()).unwrap();
        }
        assert_eq!(n, 0);
        at = end;
    }
}

fn template_windows(slot: &str, html: &str, window: usize) -> Result<String, &'static str> {
    let mut state = [0; 3];
    let mut output = Vec::new();
    let mut buf = vec![0; window + 40];
    for (kind, data) in [(1, slot.as_bytes()), (0, html.as_bytes())] {
        let mut at = 0;
        loop {
            let end = (at + window).min(data.len());
            let n = surfaces::web_surfaces_template_part(
                &data[at..end], kind, (at == 0) as u8, (end == data.len()) as u8,
                &mut state, &mut buf,
            ).unwrap();
            if n < 0 {
                return Err(template_error(n));
            }
            output.extend_from_slice(&buf[..usize::try_from(n).unwrap()]);
            if end == data.len() {
                break;
            }
            at = end;
        }
    }
    Ok(String::from_utf8(output).unwrap())
}

fn template_error(n: i64) -> &'static str {
    match n {
        -6 => "invalid slot_id",
        -7 => "deferred template must never contain inline <script>",
        -8 => "deferred template must never contain closing </template>",
        _ => panic!("unexpected template status {n}"),
    }
}

pub fn exact_stream_brotli_bytes() -> usize {
    let mut bytes = vec![0; 65536];
    let mut options = [0; 2];
    let n = surfaces::web_exact_stream_brotli_bytes(&mut bytes, &mut options).unwrap();
    super::compressed_size(&bytes[..usize::try_from(n).unwrap()], options)
}
