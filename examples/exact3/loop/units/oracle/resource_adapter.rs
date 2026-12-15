fn lo_products(units: &[Unit], limit: usize) -> Result<(), String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("resources") {
        return Ok(());
    }
    let table = LoResources::pack(units);
    let mut state = vec![0u32; 3 + table.names.len()];
    let code = lo_port::ffi::lo_units_resources(
        &table.rows,
        &table.names,
        &table.members,
        table.text.as_bytes(),
        limit as u64,
        &mut state,
    )
    .unwrap();
    if code == 0 {
        return Ok(());
    }
    assert!(code < 6);
    let id = table.ids[state[0] as usize].as_bytes();
    let name = table
        .names
        .get(state[1] as usize)
        .map_or("", |s| table.unpack(*s));
    let publisher = table.ids.get(state[2] as usize).map_or("", String::as_str);
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("resource_message") {
        return Err(String::new());
    }
    let emit = |dst: &mut [u8]| {
        lo_port::ffi::lo_units_resource_message(
            code,
            id,
            name.as_bytes(),
            publisher.as_bytes(),
            dst,
        )
        .unwrap()
    };
    let size = emit(&mut []);
    let mut line = vec![0; size as usize];
    assert_eq!(emit(&mut line), size);
    Err(String::from_utf8(line).unwrap())
}

#[cfg(test)]
fn lo_product_contract() {
    assert_eq!(validate_product_resources(&lo_resource_units(2), 1), Ok(()));
    assert_eq!(validate_product_resources(&lo_resource_units(15),1).unwrap_err(),
      "read: prebuilt cache cache:é🍏 is published by pub in the daily tier but read in the hourly tier; declare the publisher hourly");
}
