fn account_link(input:&[u8])->Result<Vec<String>,String>{
    let result=original_account_link(input);
    let symbols=ledger::live_symbols(input).unwrap().iter().map(|s|std::str::from_utf8(s).unwrap()).collect::<Vec<_>>().join("\n");
    let expected=match &result{Ok(values)=>format!("{values:?}"),Err(why)=>why.clone()};
    observe(serde_json::json!(["unit_map",[std::str::from_utf8(input).unwrap(),symbols],expected]));
    result
}
#[test]
fn repeated_archive_and_symbol_rows(){
    let single="libexact_apple_account_origin";
    for (archives,names) in [
        (vec![single,single],vec!["exact_account_view_z","exact_account_view_a","exact_account_view_z"]),
        (vec![single],vec!["exact_account_origin_x","exact_account_origin_y","exact_account_view_b"]),
        (vec!["libexact_z","libexact_b","libexact_a","libexact_b"],vec![]),
        (vec![single],vec![]),
    ] {
        let _=account_link(&map(&archives,&names));
    }
}
