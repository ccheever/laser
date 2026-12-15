fn witness_cases() {
    use serde_json::json;
    let paths = [json!([[[0, 1, 2]]])];
    for bits in 0u32..128 {
        let site = 4 + (bits & 1);
        let channel = (bits >> 1) & 1;
        let other = (bits >> 2) & 1;
        let rows = if bits & 8 != 0 {
            json!([])
        } else {
            json!([{"site":2,"what":channel}])
        };
        let channels = if other == 0 {
            json!([[0, -1]])
        } else {
            json!([[-1, 0]])
        };
        let x: f64 = if bits & 16 != 0 { 2.0 } else { 1.0 };
        let entry = json!({"site":site,"paths":[[[0,x,2]]],"rows":rows,"rowChannels":channels});
        let records = 1 + ((bits >> 5) & 1);
        let decoded = json!({"records":records,"entries":[entry]});
        let expected = if bits & 64 == 0 { 0u8 } else { 1 };
        let failures = geometry_failures(&decoded, &paths, &[4], 1);
        let paint = paint_failures(&entry, &[(6, expected)]);
        let mut want = vec![];
        for name in [
            "record-count",
            "instance-count",
            "site-keys",
            "paths-0",
            "paint-row-count",
            "paint-row-0",
            "paint-channels",
        ] {
            want.push((failures.iter().chain(paint.iter()).any(|f| f == name)) as u8);
        }
        let mut data = vec![
            records as u8,
            site as u8,
            (bits & 8 == 0) as u8,
            2,
            channel as u8,
            other as u8,
            expected,
        ];
        data.extend(x.to_le_bytes());
        emit("witness", &data, &want);
    }
}
