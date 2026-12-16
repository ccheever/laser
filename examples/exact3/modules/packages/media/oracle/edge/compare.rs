fn check_edge() -> usize {
    let mut out = [0; 256];
    let mut steps = 0;
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        let arg = scalar.to_string();
        let (tag, error) = if steps % 2 == 0 {
            (4, MediaError::InvalidConfig(arg.clone()))
        } else {
            (5, MediaError::Unavailable(arg.clone()))
        };
        let n = k::med_edge_error(16, tag, arg.as_bytes(), true, true, &mut out).unwrap();
        assert_eq!(&out[..n as usize], format!("{error:?}").as_bytes());
        let status = if tag == 4 { 15 } else { 13 };
        let n = k::med_edge_error(status, tag, arg.as_bytes(), true, true, &mut out).unwrap();
        assert_eq!(&out[..n as usize], arg.as_bytes());
        steps += 1;
    }
    steps
}
