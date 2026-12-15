fn grouped_tables()->(usize,usize,usize){
    let mut ranges_checked=0;
    let mut subsets=0;
    let mut interned=0;
    for mask in 0..1024u32{
        let removed:Vec<u32>=(0..10u32).filter(|&i|mask&(1<<i)!=0).collect();
        let remap=include!(env!("REMAP"));
        let mut ranges=Vec::new();
        let mut expected=Vec::new();
        for start in 0..=10 {
            for end in start..=10{
                ranges.extend([start,end-start]);
                expected.extend([remap(start),remap(end)-remap(start)]);
                ranges_checked+=1;
            }
        }
        let owners:Vec<_>=(1..=10).collect();
        let changes:Vec<_>=(0..10).map(|i|WebWindowsPatch{offset:i*7,size:7,remove:(mask>>i)&1}).collect();
        let mut moves=[0;30];
        let kept=web_grouped_compact(&owners,&changes,&mut [0;11],&mut moves,&mut ranges).unwrap();
        assert_eq!(ranges,expected,"mask {mask}");
        let ids:Vec<_>=(0..10).filter(|i|!removed.contains(i)).collect();
        assert_eq!(kept,ids.len() as i64);
        for (j,&i) in ids.iter().enumerate(){assert_eq!(&moves[j*3..j*3+3],&[i,i*7,7]);}
        let mut sites=ids.clone();
        sites.extend(ids.iter().rev());
        let mut actual=[0;10];
        let n=web_grouped_sites(&sites,&mut actual).unwrap();
        assert_eq!(&actual[..n as usize],ids.as_slice());
        subsets+=1;
    }
    let ramps:&[(&str,f32)]=include!(env!("RAMPS"));
    for &(key,pixels) in ramps {
        let mut bytes=[0;48];
        let mut dict=[0;4];
        let mut bits=[0;2];
        let n=web_grouped_intern(key.as_bytes(),1,2,4,&mut dict,&mut bits,&mut bytes).unwrap();
        assert_eq!(std::str::from_utf8(&bytes[..n as usize]).unwrap(),format!("{}rem",pixels/16.0),"{key}");
        assert_eq!(bits,[2,4]);
        assert_eq!(web_grouped_intern(key.as_bytes(),1,2,5,&mut dict,&mut bits,&mut bytes).unwrap(),0);
        assert_eq!(bits,[2,4]);
        interned+=1;
    }
    (ranges_checked,subsets,interned)
}
