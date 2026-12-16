fn drawers()->usize {
    let mut state=0x8b2da0dd0771e31du64;
    let mut next=|| {state=state.wrapping_mul(6364136223846793005).wrapping_add(1);(state>>32) as usize};
    let atoms=["","\n","\u{0}","a","𐐀","\u{200b}","\u{1f}","\r","\t","/","\\","\"","🎨","雪"];
    let mut compared=0;
    for i in 0..1_000_000 {
        let mut b=b" [ ".to_vec();
        for j in 0..next()%6 {
            if j!=0 {b.extend_from_slice(b",\n");}
            match next()%8 {
                0=>b.extend_from_slice(br#""\uD83D\uDE80""#),
                1=>b.extend_from_slice(br#""\u00ad\/\b\f""#),
                2=>b.extend_from_slice(br#""\uD833""#),
                3=>b.extend_from_slice(b"[]"),
                _=>{
                    let mut name=String::new();
                    for _ in 0..next()%10 { name.push_str(atoms[next()%atoms.len()]); }
                    b.extend_from_slice(&serde_json::to_vec(&name).unwrap());
                }
            }
        }
        b.extend_from_slice(b" ]\t");
        if i<256 {b=vec![91,34,i as u8,34,93];}
        else if i%3==0 {let pos=next()%b.len(); b[pos]=next() as u8;}
        else if i%7==0 {b.truncate(next()%b.len());}
        else if i==1_000 {b=format!("[\"{}\"]","x".repeat(1<<20)).into_bytes();}
        let stock=serde_json::from_slice::<Vec<String>>(&b).ok();
        let mut names=vec![k_canvas::AppleSpan::default();b.len().min(512)/2+1];
        let mut text=vec![0;b.len()];
        let n=k_canvas::apple_canvas_roster(&b,&mut names,&mut text).unwrap();
        assert_eq!(n,stock.as_ref().map_or(-1,|v|v.len() as i64),"roster {i} {b:?}");
        if let Some(stock)=stock {
            for (name,span) in stock.iter().zip(&names) {
                assert_eq!(name.as_bytes(),&text[span.start as usize..][..span.len as usize],"roster {i} {b:?}");
            }
            let lookup=atoms[next()%atoms.len()];
            let undrawn=next()%2==0;
            assert_eq!(stock.iter().any(|s|s==lookup)||(undrawn&&!lookup.is_empty()),
                k_canvas::apple_canvas_registered(&names[..n as usize],&text,lookup.as_bytes(),undrawn).unwrap(),"registration {i} {b:?}");
        }
        compared+=1;
    }
    compared
}
