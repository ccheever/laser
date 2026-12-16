fn check_listing(listing:&str, side: usize, fixed:bool) {
    let mut cursor=0;
    let mut row=[0;5];
    let expected=reference_listing(listing,side);
    for item in expected {
        let code=ffi::lo_receipts_listing(side as u32,cursor,listing.as_bytes(),&mut row).unwrap();
        match item {
            Err(msg)=>{
                assert_eq!(code,if msg=="invalid git ls-tree entry" {2}else{3},"{listing:?}");
                if fixed {println!("l\t{side}\t{}\t{cursor}\t{code}",hex(listing));}
                return
            }
            Ok((path,oid,mode))=>{
                assert_eq!(code,1,"{listing:?}");
                assert_eq!([get(listing,row[1]),get(listing,row[2]),get(listing,row[3])],[path,oid,mode]);
                let action=if !partial(path)||oid=="absent" {0} else if path=="Cargo.lock"{2}else{1};
                assert_eq!(row[4],action);
                if fixed {println!("l\t{side}\t{}\t{cursor}\t1\t{}\t{}\t{}\t{action}",hex(listing),hex(path),hex(oid),hex(mode));}
                assert!(row[0]>cursor as u64);
                cursor=row[0] as u32;
            }
        }
    }
    assert_eq!(ffi::lo_receipts_listing(side as u32,cursor,listing.as_bytes(),&mut row).unwrap(),0);
    if fixed {println!("l\t{side}\t{}\t{cursor}\t0",hex(listing));}
}

fn more(fixed:bool)->usize {
    let headers=["","x","a b","1 blob d","1 commit d ","  a\tb","\u{2003}a\tb"," a b c d","\ra\u{2002}tag oid", "100644 blob absent"];
    let paths=["Cargo.lock","Cargo.toml","copied/.toml","a","\0","x\ty","x\ny","loop/tables/units.toml","🦀"];
    if fixed {
        for s in ["","bad","\0bogus\tignore\0","h\tCargo.lock","1 b oid\ta\0\0\ra\u{2002}tag oid\tCargo.lock\0",
            "a b c d\ta","100644 blob absent\tCargo.toml","a b c\t\0c tag d\tcopied/a.toml\0tail"] {
            for side in 0..3 {check_listing(s,side,true);}
        }
        return 0
    }
    let mut seed=934013u32;
    let mut pick=|n:usize| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize%n
    };
    let mut count=0;
    for _ in 0..1_000_000 {
        let mut s=String::new();
        for _ in 0..=pick(4) {
            s+=headers[pick(headers.len())];
            if pick(5)>0 {s.push('\t');}
            s+=paths[pick(paths.len())];
            if pick(5)>0 {s.push('\0');}
        }
        check_listing(&s,pick(3),false);
        count+=1;
    }
    count
}
