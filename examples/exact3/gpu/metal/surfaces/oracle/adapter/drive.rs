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
            3 => return Err(parts(&fault.unwrap(),&result.unwrap_err(),|i,out|gm_surface_actions::gm_surfaces_rollback(i,out))) ,
            4 => unreachable!("stale synchronous completion"),
            _ => if fault.is_none() { fault = result.err(); }
        }
    }
}


// A dynamic fragment is already a native string. K selects it without
// a u32 length conversion. Only literal fragments use the ABI buffer.
pub(super) fn parts<E:std::fmt::Debug>(first:&str,second:&str,
    next:impl Fn(u32,&mut [u8])->Result<u32,E>)->String {
    let mut out=String::new();
    for i in 0.. {
        let mut literal=[0;96];
        match next(i,&mut literal).unwrap() {
            0=>break,
            1=>out.push_str(first),
            2=>out.push_str(second),
            n=>out.push_str(std::str::from_utf8(&literal[..(n-2) as usize]).unwrap()),
        }
    }
    out
}

pub(super) fn diagnostic(render:impl Fn(&mut [u8])->u32)->String {
    let mut out=vec![0;render(&mut []) as usize];
    let n=render(&mut out);
    assert_eq!(n as usize,out.len());
    String::from_utf8(out).unwrap()
}
