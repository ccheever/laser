// JSON bytes never pass through a serde visitor on this path. Inputs are
// bounded by the generated ABI's u32 lengths. Grow output on a short loan.
mod backend {
    use exact_engine_api::ea_k as k;
    pub fn normalize(kind:usize,s:&[u8])->Option<Vec<u8>> {
        let mut buf=vec![0;s.len()];
        let mut dst=vec![0;64];
        let mut row=[0;6];
        let mut rect=[0;4];
        let mut ends=vec![0;s.len()];
        let mut times=[0;2];
        let read=match kind {
            0=>if k::ea_arrival_read(s,&mut times).unwrap(){0}else{return None},
            1=>{row[0]=k::ea_stamp_read(s).unwrap();if row[0]==0{return None}0},
            2=>k::ea_decode_image(s,&mut row,&mut buf,&mut []).unwrap(),
            3=>if k::ea_box_read(s,&mut rect,&mut []).unwrap(){0}else{return None},
            4=>k::ea_list_read(s,&mut ends,&mut buf,&mut []).unwrap(),
            5=>k::ea_failure_read(s,&mut buf).unwrap(),
            _=>unreachable!()
        };
        let n=usize::try_from(read).ok()?;
        loop {
            let written=match kind {
                0=>k::ea_arrival_write(times[0],times[1],&mut dst),
                1=>k::ea_stamp_write(row[0],&mut dst),
                2=>k::ea_encode_image(&row,&buf[..n],&mut dst),
                3=>k::ea_box_wire(&rect,&mut dst),
                4=>{
                    let rows=&ends[..n/2];
                    let size=rows.last().copied().unwrap_or(0) as usize;
                    k::ea_list_wire(rows,&buf[..size],n%2==1,&mut dst)
                }
                5=>k::ea_failure_wire((n%4) as u32,&buf[..n/4],&mut dst),
                _=>unreachable!()
            }.unwrap();
            if written!= -1 {
                dst.truncate(usize::try_from(written).ok()?);
                return Some(dst)
            }
            let next=dst.len().saturating_mul(2).min(u32::MAX as usize);
            if next==dst.len(){return None}
            dst.resize(next,0);
        }
    }
    pub fn location(url:&str)->String {
        let mut size=128;
        loop {
            let mut arena=vec![0;size];
            let mut out=vec![0;size];
            let n=k::ea_location_of(url.as_bytes(),&mut arena,&mut out).unwrap();
            if n== -1 {
                let next=size.saturating_mul(2).min(u32::MAX as usize);
                assert!(next>size,"location exceeds u32 ABI");
                size=next;
                continue
            }
            out.truncate(n.try_into().unwrap());
            return String::from_utf8(out).unwrap()
        }
    }
    pub fn authority()->(u64,u32,u32,bool,u64,bool) {
        let mut words=[0;3];
        let mut counter=k::EaSerial{value:7};
        assert_eq!(k::ea_reserve(&mut counter).unwrap(),8);
        assert_eq!(counter.value,8);
        assert!(k::ea_mint(7,77,&mut words).unwrap());
        let [_,stamp,generation]=words;
        let expected=k::ea_generation(0,77).unwrap();
        assert_eq!(generation,expected);
        let wrong=k::ea_check(8,generation,stamp,7,generation,stamp,7).unwrap();
        let refused=k::ea_class_allowed(false).unwrap();
        let mut checkpoint=[7,0];
        assert_eq!(k::ea_draw_step(7,1,&mut checkpoint).unwrap(),3);
        assert_eq!(checkpoint,[counter.value,counter.value]);
        let first=k::ea_draw_stamp(7,0).unwrap();
        let second=k::ea_draw_stamp(7,first).unwrap();
        (stamp,wrong,refused,first!=second,k::ea_generation_std(0,0,0).unwrap(),
            ((1<<52)..(1<<53)).contains(&generation))
    }
}
