pub mod k {
    include!(env!("BINDINGS"));
}

pub fn emit(op: u32, flags: u32, source: &str) -> Result<String, String> {
    let mut status = [9];
    let mut dst = vec![0; source.len() + 256];
    loop {
        let size = k::web_bindings_emit(op, flags, source.as_bytes(), &mut status, &mut dst).unwrap();
        if size == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(usize::try_from(size).unwrap());
        let text = String::from_utf8(dst).unwrap();
        return match status[0] {
            0 => Ok(text),
            5 => Err(text),
            _ => panic!("unexpected binding status"),
        };
    }
}
pub use k::*;
