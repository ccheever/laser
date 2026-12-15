pub(crate) fn facts(epoch: Option<&str>, zone: Option<&str>) -> Result<Launch, String> {
    #[derive(Default)]
    struct Cache {
        keys: Vec<u8>,
        ends: Vec<u32>,
        results: Vec<Result<Launch, String>>,
    }
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let mut cache = CACHE.get_or_init(Default::default).lock().unwrap();
    let e = epoch.unwrap_or("").as_bytes();
    let z = zone.unwrap_or("").as_bytes();
    let mut key = vec![0; e.len() + z.len() + 4];
    let (mut split, mut size) = (0, 0);
    let status = crate::dt_ffi::dt_launch_key(epoch.is_some(), zone.is_some(), e, z,
        &cache.keys, &cache.ends, &mut key, &mut split, &mut size).unwrap();
    if status == 0 { return Ok(Launch::default()); }
    let i = (status - 1) as usize;
    if i == cache.results.len() {
        let (e, z) = key[..size as usize].split_at(split as usize);
        let result = resolve(std::str::from_utf8(e).unwrap(), std::str::from_utf8(z).unwrap());
        let base = u32::try_from(cache.keys.len()).unwrap();
        cache.keys.extend(&key[..size as usize]);
        cache.ends.extend([base + split, base + size]);
        cache.results.push(result);
    }
    cache.results[i].clone()
}
