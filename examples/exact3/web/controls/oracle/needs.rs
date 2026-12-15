fn kind_code(node: u8, name: &str) -> u32 {
    if node != 2 {
        return u32::from(node);
    }
    match name {
        "button" => 0,
        "checkbox" => 2,
        "range" => 3,
        "select" => 4,
        "switch" => 5,
        "date" => 6,
        "time" => 7,
        _ => 8,
    }
}
fn capture_needs(plan: &Plan, n: &Needs) {
    let (doc, rows) = inputs(plan);
    let names = [
        "cancel",
        "composition",
        "early",
        "hold",
        "offer",
        "readonly",
        "settle",
        "unread",
        "writer",
    ];
    let mut masks = vec![0u32; rows.len()];
    for (site, parts) in &n.controls {
        for p in parts {
            masks[*site] |= 1 << names.iter().position(|n| n == p).unwrap();
        }
    }
    let combined = n.union.iter().fold(0u32, |m, p| {
        m | 1 << names.iter().position(|n| n == p).unwrap()
    });
    super::snapshot(serde_json::json!([
        "needs",
        doc,
        rows,
        masks,
        combined | ((n.early_input.is_some() as u32) << 9)
    ]));
}
