fn received_bytes(bytes: &[u8], slot: u64) -> &[u8] {
    let a = slot as u32 as usize;
    &bytes[a..a + (slot >> 32) as usize]
}
fn incoming_stage(raw: &str) -> Result<StagedEnvelope, String> {
    let mut text = vec![0; raw.len()];
    let mut slots = [0; 4];
    let mask = k::xcli_incoming(false, raw.as_bytes(), &mut text, &mut slots).unwrap();
    if mask == -1 {
        return Err(serde_json::from_str::<StagedEnvelope>(raw)
            .unwrap_err()
            .to_string());
    }
    assert_eq!(mask, 15);
    Ok(StagedEnvelope {
        payload: serde_json::from_slice(received_bytes(raw.as_bytes(), slots[0])).unwrap(),
        secret_matches: slots[1].try_into().unwrap(),
        high_entropy_hits: slots[2].try_into().unwrap(),
        payload_sha256: std::str::from_utf8(received_bytes(&text, slots[3]))
            .unwrap()
            .to_owned(),
    })
}
fn incoming_response(raw: &str) -> Result<(u32, Value), String> {
    let mut text = vec![0; raw.len()];
    let mut slots = [0; 4];
    let mask = k::xcli_incoming(true, raw.as_bytes(), &mut text, &mut slots).unwrap();
    if mask == -1 {
        return Err(serde_json::from_str::<Value>(raw).unwrap_err().to_string());
    }
    assert!((0..=3).contains(&mask));
    let value = |i: usize| {
        (mask & (1i64 << i) != 0)
            .then(|| std::str::from_utf8(received_bytes(&text, slots[i])).unwrap())
    };
    Ok((mask as u32, json!({"id":value(0),"deleteToken":value(1)})))
}
