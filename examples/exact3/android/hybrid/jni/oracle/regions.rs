// Store every generated answer and the complete sequence of host effects.
// The captured executable runs first. No hash substitutes for equality.
fn compare_stream(name: &str, mut generate: impl FnMut(u64, &mut Vec<u8>)) {
    use std::io::{Read, Write};
    let file = std::path::PathBuf::from(std::env::var_os("AH_ADAPTER").unwrap()).join(name);
    let capture = std::env::var_os("AH_MODE").is_some();
    let mut save = capture.then(|| std::io::BufWriter::new(std::fs::File::create(&file).unwrap()));
    let mut load = (!capture).then(|| std::io::BufReader::new(std::fs::File::open(&file).unwrap()));
    let mut got = Vec::new();
    let mut want = Vec::new();
    let mut seed = 0x8975a1c726f5fcabu64;
    let n = if std::env::var_os("AH_JNI_QUICK").is_some() {
        1024
    } else {
        1000000
    };
    for i in 0..n {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        got.clear();
        generate(seed, &mut got);
        if let Some(w) = &mut save {
            w.write_all(&(got.len() as u32).to_le_bytes()).unwrap();
            w.write_all(&got).unwrap();
        }
        if let Some(r) = &mut load {
            let mut len = [0; 4];
            r.read_exact(&mut len).unwrap();
            assert_eq!(u32::from_le_bytes(len) as usize, got.len(), "{name} {i}");
            want.resize(got.len(), 0);
            r.read_exact(&mut want).unwrap();
            assert_eq!(got, want, "{name} {i} {seed}");
        }
    }
    if let Some(w) = &mut save {
        w.flush().unwrap();
    }
    if let Some(r) = &mut load {
        assert_eq!(r.read(&mut [0]).unwrap(), 0);
    }
}

#[test]
fn ah_generated_regions() {
    let mut t = table();
    t[171] = length as _;
    t[176] = mk_bytes as _;
    t[184] = get_bytes as _;
    t[192] = release_bytes as _;
    t[208] = put_bytes as _;
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    compare_stream("regions.bin", |seed, got| {
        reset(
            [0, 6, 9, 14][(seed % 4) as usize],
            ((seed >> 2) % 5) as i32 - 1,
        );
        let arr = if seed % 4 == 1 {
            ptr::null_mut()
        } else {
            ptr::dangling_mut()
        };
        let read = unsafe { raw::read_byte_array(env, arr) };
        got.push(read.is_some() as u8);
        if let Some(bytes) = read {
            got.push(bytes.len() as u8);
            got.extend(bytes);
        }
        let n = (seed >> 8) % 9;
        got.push(
            !unsafe { raw::new_byte_array(env, &seed.to_le_bytes()[..n as usize]) }.is_null() as u8,
        );
        EVENTS.with(|e| got.extend_from_slice(&e.borrow()));
    });
}
