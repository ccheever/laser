use std::collections::BTreeMap;
fn head(cfg: StreamingHeadConfig) {
    let mut rows = vec![cfg.stream_script_src.clone(),cfg.inline_css.clone().unwrap_or_default()];
    for (key,(url,digest)) in &cfg.import_map {
        rows.extend([key.clone(),url.clone(),digest.clone()]);
    }
    rows.extend(cfg.frame_origins.iter().cloned());
    let result=match emit_streaming_document_head(&cfg) {
        Ok(o)=>[o.head_html,o.csp_header,o.import_map_sha256,o.stream_script_sri].map(|s|hex(&s)).join(","),
        Err(exact_static_web::chunk_api::CspError::InvalidFrameOrigin)=>"-5".into(),
        Err(e)=>panic!("{e:?}")
    };
    println!("{}\t{}\t{}\t{}",cfg.import_map.len(), u8::from(cfg.inline_css.is_some()),
        rows.iter().map(|s|hex(s)).collect::<Vec<_>>().join(","),result);
}
fn heads() {
    original_heads();
    for origin in [None,Some("https://example.org:65535"), Some("http://bad"), Some("https://a:65536")] {
        for css in [None,Some(""),Some("<!--</sTYle>é")] {
            let mut import_map=BTreeMap::new();
            if css.is_some() {
                for (spec,url,digest) in [("a","/z","ignored"),("b","/z","last"),("é\n","/a<-->\u{2028}","a\"\\\0")] {
                    import_map.insert(spec.into(),(url.into(),digest.into()));
                }
            }
            head(StreamingHeadConfig{import_map,stream_script_src:"/\"a&b".into(),
                inline_css:css.map(String::from),frame_origins:origin.into_iter().map(String::from).collect()});
        }
    }
}
