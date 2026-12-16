pub(crate) fn web_records_visitors() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("provenance.json"), b"null").unwrap();
    let e = crate::provenance::why(dir.path(), "x").unwrap_err();
    assert_eq!(
        e,
        "invalid type: null, expected struct Provenance at line 1 column 4"
    );
    let out = dir.path().canonicalize().unwrap();
    let stamp = directory(&out).unwrap();
    let mut value = serde_json::json!(["tool","app",[0,1,-1,2],{"target":"dest","key":"k","previous_key":null,"steps":[{"name":"publication","status":"rebuilt","inputs":[]}]},{},null,[]]);
    let raw = serde_json::to_vec(&value).unwrap();
    let _: Receipt = serde_json::from_slice(&raw).unwrap();
    value[2] = serde_json::json!(stamp);
    value[3]["target"] = serde_json::json!(out);
    fs::write(sidecar(&out, stamp), serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(why(&out, None, "tool").unwrap().key, "k");
}
