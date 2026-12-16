use ts_k_ffi::driver::ffi;

pub(super) fn argv(kind: u32, entry: &str, args: &[String]) -> Vec<String> {
    let definitions = args.join("\0");
    let mut dst = vec![0; 512 + entry.len() + definitions.len()];
    let n = ffi::ts_argv(kind, entry.as_bytes(), definitions.as_bytes(), &mut dst).unwrap();
    std::str::from_utf8(&dst[..usize::try_from(n).unwrap()])
        .unwrap()
        .split('\0')
        .map(str::to_owned)
        .collect()
}

pub(super) fn files(entry: &str, keys: &[String], extensions: bool) -> (Vec<u8>, Vec<u8>, usize) {
    let mut names = Vec::new();
    let ends = keys
        .iter()
        .map(|k| {
            names.extend(k.bytes());
            u32::try_from(names.len()).unwrap()
        })
        .collect::<Vec<_>>();
    let mut harness = vec![0; 2048];
    let first = loop {
        let n = ffi::ts_harness(entry.as_bytes(), &names, &ends, &mut harness).unwrap();
        if n == 0 {
            harness.resize(harness.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        harness.truncate(n as u32 as usize);
        break (n >> 32) as usize;
    };
    let mut config = vec![0; 512 + entry.len() * 6];
    let n = ffi::ts_config(entry.as_bytes(), extensions, &mut config).unwrap();
    config.truncate(n.try_into().unwrap());
    (harness, config, first)
}

pub(super) fn bind(bundle: &str) -> String {
    let mut dst = vec![0; bundle.len() + 128];
    let n = ffi::ts_bind(bundle.as_bytes(), &mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
