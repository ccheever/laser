use std::{collections::BTreeMap, fs::OpenOptions, io::Write, sync::{LazyLock,Mutex}};
static SEEN: LazyLock<Mutex<BTreeMap<Vec<u32>,Vec<u32>>>>=LazyLock::new(Default::default);
pub fn record(src:&[u32],dst:&[u32]){
    let mut seen=SEEN.lock().unwrap();
    if let Some(previous)=seen.get(src) {
        assert_eq!(previous,dst);
        return;
    }
    seen.insert(src.to_vec(),dst.to_vec());
    let mut f=OpenOptions::new().create(true).append(true).open(std::env::var("GD_TRACE").unwrap()).unwrap();
    let data:Vec<u8>=[src.len() as u32,dst.len() as u32].iter().chain(src).chain(dst).flat_map(|x|x.to_le_bytes()).collect();
    f.write_all(&data).unwrap();
}
