// Wire values and malformed prefixes are checked before translating a
// normalized value into the same tags used by the live source adapter.
fn packed(i: usize, bytes: &[u8], s: &str, dst: &mut [u8]) {
    use plan_oracle::Value;
    let mut data = Vec::new();
    match i % 12 {
        0 => data.extend_from_slice(bytes),
        1 => data.extend([1, bytes[2]]),
        2 => {
            data.push(0);
            data.extend_from_slice(&bytes[1..9])
        }
        3 => {
            data.push(2);
            data.extend((u32::try_from(s.len()).unwrap()).to_le_bytes());
            data.extend(s.as_bytes())
        }
        4 => data.extend([2, 1, 0, 0, 0, bytes[3]]),
        5 => {
            data.resize(63 + (i / 12) % 3, 5);
            data.push(3)
        }
        6 => data.extend([7, 3, 0, 0, 0, 5, 1, bytes[5], 3, 4]),
        7 => data.extend([6, 2, 0, 0, 0, 4, 6, 0, 0, 0, 0]),
        8 => {
            data.push(0);
            data.extend(f64::NAN.to_le_bytes())
        }
        9 => data.extend([2, 255, 255, 255, 255]),
        10 => {
            data.push(bytes[4]);
        }
        _ => data.extend([3, 4]),
    }
    if i % 11 == 0 {
        data.truncate(bytes[7] as usize % (data.len() + 1))
    }
    let mut buf = vec![0; data.len()];
    let n = k::project::pa_value_bytes(&data, &mut buf).unwrap() as usize;
    let want = Value::from_bytes(&data);
    assert_eq!(n > 0, want.is_ok(), "wire {i} {data:?}");
    let got = k::web_sources_placeholder(
        &buf[..n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n + 1],
        &mut vec![0; n],
        dst,
    )
    .unwrap();
    match want {
        Err(_) => assert_eq!(got, -80, "wire {i} {data:?}"),
        Ok(v) => compare("wire", &data, value(&v), dst, got),
    }
}
