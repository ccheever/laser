use super::k;

#[no_mangle]
pub extern "C" fn particle_arrivals() -> u32 {
    let mut state = [0; 3];
    assert_eq!(k::g2_arrival_next(0, &mut state).unwrap(), 1);
    let pairs = arrival::frames(state[1] as u8, state[2] != 0);
    let count = u32::try_from(pairs.len()).unwrap();
    let mut bytes = Vec::new();
    loop {
        let op = k::g2_arrival_next(count, &mut state).unwrap();
        let i = state[1] as usize;
        let current = match op {
            2 => &pairs[i].0,
            3 => &pairs[i].1,
            9 => return super::packet(op, bytes),
            _ => unreachable!(),
        };
        let encoded = exact_gpu_device::encode(current);
        let start = bytes.len();
        let end = k::g2_arrival_end(start as u32, u32::try_from(encoded.len()).unwrap()).unwrap();
        assert_ne!(end, 0);
        bytes.resize(end as usize, 0);
        assert!(k::g2_frame_packet(&encoded, &mut bytes[start..]).unwrap());
    }
}
