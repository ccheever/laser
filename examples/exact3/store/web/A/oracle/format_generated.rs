    // Keep the full host extent independent of the projected key loan.
    let mut projected = [0; 2];
    let extent = k::sw_a_decode_extent(&entry[..entry.len().min(65541)],
        entry.len() as u64, &mut projected).unwrap();
    assert_eq!((extent, projected), (taken as u64, fields));
    let offset = match i % 8 {
        0 => usize::MAX,
        1 => u32::MAX as usize,
        2 => entry.len(),
        _ => (a as usize) % (entry.len()+1),
    };
    let want = format::word::<4>(&entry,offset);
    assert_eq!(k::sw_a_word_fits(entry.len() as u64, offset as u64, 4).unwrap(), want.is_some());
    let mut w=[0;4]; let mut x=[0]; let mut y=[0];
    assert_eq!(k::sw_word(&entry,offset as u64,&mut w).unwrap().then_some(w), want);
    assert_eq!(k::sw_a_u32_at(&entry,offset as u64,&mut x).unwrap().then_some(x[0]),
        format::u32_at(&entry,offset));
    assert_eq!(k::sw_a_u64_at(&entry,offset as u64,&mut y).unwrap().then_some(y[0]),
        format::u64_at(&entry,offset));
    assert_eq!(k::sw_a_reserve(key.len() as u64, value.map_or(0, |v| v.len() as u64),
        value.is_none()).unwrap(), bytes.len() as u64);
    static WIDE: std::sync::OnceLock<Box<[u32;4096]>>=std::sync::OnceLock::new();
    let tables=WIDE.get_or_init(||{
        let mut t=Box::new([0;4096]);
        assert!(k::sw_wide_new(&mut t[..]).unwrap());
        t
    });
    let mut data=vec![0;entry.len()];
    let start=k::sw_a_initial().unwrap();
    let raw=k::sw_a_extend(start,&entry,&mut data).unwrap();
    assert_eq!(data,entry);
    assert_eq!(raw,u64::from(k::sw_a_scalar(start,&entry).unwrap()));
    assert_eq!(raw,u64::from(k::sw_a_wide(&tables[..],start,&entry).unwrap()));
    assert_eq!(k::sw_finish(raw as u32).unwrap(),format::checksum(&[&entry]));
