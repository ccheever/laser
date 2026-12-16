// The provider owns the typed Admitted and Session. Its new() performs
// transfer, admission and support checking together and returns the
// original String on failure. Keep all arguments alive through boot.
let mut fields = [0; 5];
let ready = cl_abi::peer::ffi::cl_peer_boot(
    session_id, now.to_bits(), space.width, space.height,
    column as u32, u32::from(host_facts.is_some()), &mut fields,
).unwrap();
let column_error = || {
    let mut message = [0; 64];
    let n = cl_abi::peer::ffi::cl_peer_column_error(&mut message).unwrap();
    String::from_utf8(message[..n as usize].to_vec()).unwrap()
};
if !ready {
    return Err(column_error());
}
let inputs = exact_core::layout_seam::SessionInputs::with_column(session_id, fields[0] as usize)
    .ok_or_else(column_error)?;
let column = METRIC_COLUMNS[fields[1] as usize];
let mut links = match fields[4] {
    BOUND_ROWS => dynamic_for::<BOUND_ROWS>(column),
    IMAGE_ROWS => dynamic_for::<IMAGE_ROWS>(column),
    _ => unreachable!(),
};
links.property_mask = fields[2];
let admitted = exact_core_plan::Admitted::<true, { u32::MAX }>::new(plan, links)?;
admitted.boot_with_facts(inputs, space, location, now, match fields[3] {
    0 => None,
    1 => host_facts,
    _ => unreachable!(),
})
