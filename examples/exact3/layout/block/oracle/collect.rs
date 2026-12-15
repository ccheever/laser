pub fn record_packet(input:&[u32],output:&[u32]){
    use std::io::Write;
    thread_local! { static SEEN:std::cell::RefCell<std::collections::HashSet<Vec<u32>>>=Default::default(); }
    let v=[input,output].concat();
    SEEN.with(|set|{
        if !set.borrow_mut().insert(v.clone()){return}
        let mut bytes=b"LBFx".to_vec();
        bytes.extend((v.len() as u32).to_le_bytes());
        for w in v {bytes.extend(w.to_le_bytes());}
        bytes.extend(b"LB!!\n");
        std::io::stdout().write_all(&bytes).unwrap();
    });
}
