// Exercise the pinned boot function on the same strings as the K export.
#[test]
fn web_split_generated_boot() {
    let atoms=["","-","--","-->","->","<",">","</script>","<!--","\"","\\","\n",
        "\0","\u{1}","\u{1f}","\u{7f}","\u{2026}","\u{2027}","\u{2028}","\u{2029}",
        "\u{202a}","€","𝕂","\u{10ffff}"];
    let mut seed=0xb54cdc13u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    let mut counts=[0usize;5];
    let mut dst=vec![0u8;4096];
    for i in 0..1_000_000 {
        let mut value=|| {
            let mut s=String::new();
            for _ in 0..next()%8 {s.push_str(atoms[next()%atoms.len()]);}
            s
        };
        let mut runtime=value();
        if i%11==0 {runtime="\u{2029}\u{1}\u{1f}\u{7f}".into();}
        let pairs=(0..i%4).map(|_|(value(),value())).collect::<Vec<_>>();
        let routes=pairs.iter().map(|(n,p)|(n.as_str(),p.as_str())).collect::<Vec<_>>();
        let expected=original_boot(&runtime,&routes);
        let (mut store,mut rows)=super::split_pairs(routes.iter().copied());
        let mut raw=runtime.into_bytes();
        let mut cap=expected.len();
        let (class,want)=match i%10 {
            0=>{raw.push(255);(2,-2)},
            1 if !store.is_empty()=>{store[0]=255;(2,-2)},
            2 if !rows.is_empty()=>{rows[0]=u32::MAX;(3,-2)},
            3=>{rows.push(0);(4,-3)},
            4|5=>{cap-=1;(1,-1)},
            _=>(0,cap as i64)
        };
        dst[cap]=0x5a;
        let got=split_k::web_split_boot(&raw,&store,&rows,&mut dst[..cap]).unwrap();
        assert_eq!(got,want,"boot {i}: {raw:?} {store:?} {rows:?}");
        assert_eq!(dst[cap],0x5a,"overrun boot {i}: {raw:?} {store:?} {rows:?}");
        if got>=0 {assert_eq!(&dst[..cap],expected.as_bytes(),"boot {i}: {raw:?} {routes:?}");}
        counts[class]+=1;
    }
    eprintln!("SPLIT-BOOT {counts:?}");
}
