let cpu = super::format::crc32_instructions();
let mut state = [0; 4];
#[cfg(any(test, feature = "observe"))]
{ state[3] = CRC32_BYTES.get(); }
let mut bytes = &[][..];
let mut reply = 0;
loop {
    let op = k::sw_a_ieee_next(&mut state, parts.len() as u64, true, cpu.is_some(), bytes, reply).unwrap();
    match op {
        0 => {
            #[cfg(any(test, feature = "observe"))]
            CRC32_BYTES.set(state[3]);
            return state[2] as u32;
        }
        1 => bytes = parts[state[1] as usize],
        2 => {
            bytes = parts[state[1] as usize];
            reply = cpu.as_ref().unwrap().update_crc32(!(state[2] as u32), bytes);
        }
        _ => unreachable!(),
    }
}
