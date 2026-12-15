pub fn sha256_b64(bytes: &[u8]) -> String {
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
        super::span(&mut store, &mut rows, origin.as_bytes());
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
                capacity = capacity.checked_mul(2).unwrap();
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
    let mut dst = vec![0; slot_id.len() + inner_html.len() + 40];
    let n = surfaces::web_emit_deferred_slot_template(
        slot_id.as_bytes(),
        inner_html.as_bytes(),
        &mut dst,
    )
    .unwrap();
    match n {
        -6 => Err("invalid slot_id"),
        -7 => Err("deferred template must never contain inline <script>"),
        -8 => Err("deferred template must never contain closing </template>"),
        _ => {
            dst.truncate(n.try_into().unwrap());
            Ok(String::from_utf8(dst).unwrap())
        }
    }
}
