pub fn hole_info_json(info:&contract_types::HoleInfo) -> serde_json::Value {
    let mut loan=EditsLoan::default();
    loan.string(&info.context);
    loan.string(&info.expected);
    loan.rows.push(info.in_scope.len()as u64);
    for (name,t) in &info.in_scope {
        loan.string(name);
        loan.string(t);
    }
    for name in &info.candidates{loan.string(name);}
    let bytes=wire_bytes(|dst|cli_k::wire::cli_hole_info_json(&loan.bytes,&loan.rows,dst).unwrap());
    serde_json::from_slice(&bytes).unwrap()
}
