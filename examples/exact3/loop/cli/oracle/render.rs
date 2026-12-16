fn responses() {
    let mut results = vec![];
    for name in [
        "",
        "a",
        "δ\n\"\\",
        "test\u{0}\u{1}\u{7}\u{8}\t\n\u{b}\u{c}\r\u{1f} x\u{7f}",
    ] {
        let loads = [name, "1", "2", "3", "4"];
        let row = json!({"unit":name,"load_before":loads,"readings_ms":[0,1,2,3,u64::MAX],"measured_ms":u64::MAX,"budget_ms":84});
        let selection = json!({"path":name,"measured_ms":9,"units":[{"check":"cargo test","id":name,"measured_ms":null},{"check":"true","id":"z","measured_ms":0}]});
        let errors = vec![name, "other"];
        let measured =
            json!({"passed":false,"measurements":[row,row],"check":true,"failures":errors});
        let chosen =
            json!({"passed":true,"margin_ms":30000,"selections":[selection],"failures":[]});
        let command = match name {
            "" => "scripts/gate",
            "a" => "exact-loop defects",
            _ => "scripts/hourly",
        };
        let error = json!({"schema":1,"passed":false,"failures":[{"unit":"operation","command":command,"reason":format!("check-failed: {name}")}]});
        results.push(json!([
            name,
            row.to_string(),
            selection.to_string(),
            measured.to_string(),
            chosen.to_string(),
            error.to_string()
        ]));
    }
    println!("{}", json!(results));
}
