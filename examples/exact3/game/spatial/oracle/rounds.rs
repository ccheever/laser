pub fn capture(){
    use std::io::Write;
    let mut out=std::io::BufWriter::new(std::io::stdout());
    let mut emit=|word:u32|out.write_all(&word.to_le_bytes()).unwrap();
    let mut state=0x13567463_u32;
    let mut sample=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);(state%9) as i32-4};
    let bounds=([-3,-2,-1],[3,2,1]);
    let view=View{occupied:Some(bounds),index:Index{size:2.}};
    for i in 0..96 {
        let c=[sample(),sample(),sample()];
        let r=(i%8) as i64;
        for v in c{emit(v as u32);}
        emit(u32::try_from(r).unwrap());
        let n=view.ring_size(c,r);
        emit(u32::try_from(n).unwrap());
        let mut count=0;
        view.ring(c,r,|k|{count+=1;for v in k {emit(v as u32);}});
        assert_eq!(n,count);
    }
    for i in 0..48 {
        let o=[sample()*3,sample(),sample()];
        let d=[if i%2==0 {1}else{-1},sample(),sample()];
        for v in o.into_iter().chain(d){emit(v as u32);}
        let mut jobs=Vec::new();
        if let Some(mut walk)=Walk::new(&view,o.map(f64::from),d.map(f64::from),40.) {
            let mut budget=view.occupied();
            let mut fallback=Vec::new();
            while walk.step(&view,0,&mut budget,&mut jobs,&mut fallback){}
            assert!(fallback.is_empty());
        }
        emit(u32::try_from(jobs.len()).unwrap());
        for (lo,hi) in jobs{for v in lo.into_iter().chain(hi){emit(v as u32);}}
    }
}
