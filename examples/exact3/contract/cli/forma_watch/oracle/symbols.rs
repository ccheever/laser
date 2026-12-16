mod fw { include!("abi/watch.rs"); include!("pool.rs"); }
fn main(){
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut expected=std::collections::HashMap::<Vec<u8>,u32>::new();
    let mut state=fw::WatchPool::default();
    let mut seed=0x5ee1u32;
    let mut buf=[0;40];
    for i in 0..count {
        if i%128==0 {expected.clear();state=fw::WatchPool::default();}
        let raw=i%3!=0;
        let n=i%41;
        for b in &mut buf[..n] {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *b=if i%5==0 {b'a'}else{(seed>>24) as u8};
        }
        let key=&buf[..n];
        if !raw && std::str::from_utf8(key).is_err(){
            let n=fw::cli_fw_intern(&mut state.head,&mut state.rows,&mut state.data,&mut state.table,key,false).unwrap();
            assert_eq!(n,-2,"{i}: {key:?}");
            continue
        }
        let fresh=expected.len() as u32;
        let id=*expected.entry(key.to_vec()).or_insert(fresh);
        assert_eq!(state.intern(key,raw),id,"{i}: {key:?}");
        assert_eq!(state.bytes(id),key,"{i}: {key:?}");
        assert_eq!(state.head.count as usize,expected.len());
    }
    eprintln!("compared {count} symbol inputs");
}
