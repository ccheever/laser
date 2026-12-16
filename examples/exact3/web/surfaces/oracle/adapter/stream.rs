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
    let (mut store, mut rows) = (Vec::new(), Vec::new());
    for item in [
        &cfg.stream_script_src[..],
        cfg.inline_css.as_deref().unwrap_or_default(),
    ] {
        super::span(&mut store, &mut rows, item.as_bytes());
    }
    for (key, (url, digest)) in &cfg.import_map {
        for s in [key, url, digest] {
            super::span(&mut store, &mut rows, s.as_bytes());
        }
    }
    for origin in &cfg.frame_origins {
        super::span(&mut store, &mut rows, super::probe_bytes(origin));
    }
    let mut capacity = (store.len() + 1024).min(u32::MAX as usize);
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
                assert!(next > capacity, "packed head exceeds the slice ABI");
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
