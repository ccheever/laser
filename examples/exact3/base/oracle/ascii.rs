include!("ascii_sets.rs");
fn main() {
    let mut rng=Seed(0x481da9);
    for x in 0..=255u8 {
        assert_eq!(base_ascii_byte(x,false).unwrap(),x.to_ascii_lowercase());
        assert_eq!(base_ascii_byte(x,true).unwrap(),x.to_ascii_uppercase());
        for y in 0..=255u8 {
            assert_eq!(base_ascii_eq(&[x],&[y]).unwrap(),x.eq_ignore_ascii_case(&y));
            let s=[b'%',x,y];
            let mut out=[0;3];
            let want=percent_decode(&s).collect::<Vec<_>>();
            assert_eq!(base_percent_decode(&s,&mut out).unwrap(),want.len() as i64);
            assert_eq!(&out[..want.len()],want);
        }
    }
    for i in 0..2048 {
        let s=rng.bytes(i%257);
        for (j,&set) in SETS.iter().enumerate() {
            let want=encoded(&s,set);
            let mut out=vec![0;want.len()];
            assert_eq!(base_percent(&s,j as u32,&mut out).unwrap(),want.len() as i64);
            assert_eq!(out,want);
            out.fill(0);
            assert_eq!(base_percent_custom(&s,&mask(set),&mut out).unwrap(),want.len() as i64);
            assert_eq!(out,want);
            if !out.is_empty() {
                out.pop();
                assert_eq!(base_percent(&s,j as u32,&mut out).unwrap(),-1);
            }
        }
        let want=percent_decode(&s).collect::<Vec<_>>();
        let mut out=vec![0;want.len()];
        assert_eq!(base_percent_decode(&s,&mut out).unwrap(),want.len() as i64);
        assert_eq!(out,want);
        if !out.is_empty() {
            out.pop();
            assert_eq!(base_percent_decode(&s,&mut out).unwrap(),-1);
        }
    }
    let mut count=0;
    for i in 0..1_000_000 {
        let mut s=rng.bytes(i%27);
        s.extend_from_slice(b"+%20%");
        s.extend_from_slice(&rng.bytes(i%4));
        let want=percent_decode(&s).collect::<Vec<_>>();
        let mut dst=[0;128];
        assert_eq!(base_percent_decode(&s,&mut dst).unwrap(),want.len() as i64,"{s:?}");
        assert_eq!(&dst[..want.len()],want,"{s:?}");
        let j=i%SETS.len();
        let want=encoded(&s,SETS[j]);
        let n=base_percent(&s,j as u32,&mut dst).unwrap(); {
            assert_eq!(n,want.len() as i64,"{s:?}");
            assert_eq!(&dst[..want.len()],want,"{s:?}");
        }
        let n=base_percent_custom(&s,&mask(SETS[j]),&mut dst).unwrap();
        assert_eq!(n,want.len() as i64,"{s:?}");
        assert_eq!(&dst[..want.len()],want,"{s:?}");
        count+=1;
    }
    println!("{count} generated named and custom encodings and decodes");
    println!("65536 ASCII pairs and escape pairs, 26624 encodings over 13 sets, 2048 decodes");
}
