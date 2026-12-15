use web_sources_abi as k;

fn write_k(size: usize, mut call: impl FnMut(&mut [u8]) -> Result<i64,k::LaserError>) -> Checked<String> {
    let mut buf = vec![0; size.max(128)];
    loop {
        let n = call(&mut buf).expect("K emission trapped");
        if n == -1 {
            buf.resize(buf.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        if n < 0 {
            let mut message = [0;512];
            let size = k::web_sources_error(n, &mut message).unwrap();
            assert!(size > 0, "unexpected K result {n}");
            return Err(String::from_utf8(message[..size as usize].into()).unwrap());
        }
        return Ok(String::from_utf8(buf[..n as usize].into()).unwrap());
    }
}

pub(crate) fn selected(plan: &Plan, pointer: exact_plan::StrId, value: &str) -> String {
    write_k(128, |out| k::web_sources_selected(plan.str(pointer).as_bytes(),value.as_bytes(),out)).unwrap()
}

pub(crate) fn carrier(row: Carrier) -> Result<(), &'static str> {
    match k::web_sources_carrier(row as u8).unwrap() {
        0 => Ok(()),
        1 => {
            static MESSAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            Err(MESSAGE.get_or_init(|| write_k(256, k::web_sources_carrier_error).unwrap()))
        }
        _ => unreachable!(),
    }
}
