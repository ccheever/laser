use crate::fault::Fault;

pub fn varint(bytes: &[u8], out: &mut [u32]) -> Result<usize, Fault> {
    let mut at = 0;
    let mut count = 0;
    while at < bytes.len() {
        let mut value: u32 = 0;
        let mut shift = 0;
        loop {
            if at == bytes.len() {
                return Err(Fault::Cut);
            }
            let b = bytes[at];
            at += 1;
            if shift == 28 && b > 15 {
                return Err(Fault::TooLarge);
            }
            value |= ((b & 127) as u32) << shift;
            if b < 128 {
                break;
            }
            shift += 7;
        }
        if count == out.len() {
            return Err(Fault::Full);
        }
        out[count] = value;
        count += 1;
    }
    Ok(count)
}
