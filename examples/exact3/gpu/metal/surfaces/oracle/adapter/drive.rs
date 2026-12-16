// Every effect is synchronous to this loan. Only the native operation
// itself may enqueue work, retaining its own completion on the host.
pub(super) fn drive(
    start: u32, first: u64, second: u64,
    mut effect: impl FnMut(u32) -> Result<u64, String>,
) -> Result<(), String> {
    let mut request = gm_surfaces::GmRequest::default();
    let mut code = gm_surfaces::gm_surfaces_begin(&mut request, 1, start, first, second).unwrap();
    let mut fault = None;
    loop {
        let mut reply = gm_surfaces::GmCompletion {
            generation: request.generation, ticket: request.ticket, ..Default::default()
        };
        let result = effect(code.checked_sub(1536).unwrap());
        match &result {
            Ok(value) => reply.value = *value,
            Err(_) => reply.status = 1,
        }
        code = gm_surfaces::gm_surfaces_step(&mut request, &reply).unwrap();
        match code {
            0 => return Ok(()),
            2 => return Err(fault.or(result.err()).unwrap()),
            3 => return Err(format!("{}; {}; fix: replace the layer",fault.unwrap(),result.unwrap_err())),
            4 => unreachable!("stale synchronous completion"),
            _ => if fault.is_none() { fault = result.err(); }
        }
    }
}
