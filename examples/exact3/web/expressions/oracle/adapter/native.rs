    // The bindings provider still owns constant evaluation. Decode and
    // order the resulting string map in K before choosing the live path.
    if !dataset_reads_runtime(plan, code) {
        if let Some(value) = crate::bindings::constant_value(plan, code) {
            if let Some(raw) = value.as_str() {
                let mut scratch = vec![0; raw.len()];
                let mut capacity = 128usize;
                loop {
                    let mut dst = vec![0; capacity];
                    let n = dataset_k::web_dataset_constant(true, false, raw.as_bytes(),
                        &mut scratch, &mut [0;2], &mut dst).unwrap();
                    if n == -9 { break; }
                    if n == -1 {
                        capacity = capacity.checked_mul(2).unwrap();
                        continue;
                    }
                    dst.truncate(n.try_into().unwrap());
                    return Ok(String::from_utf8(dst).unwrap());
                }
            }
        }
    }
