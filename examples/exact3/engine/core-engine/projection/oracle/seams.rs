mod ledger {
    include!("abi/ledger.rs");
}

// Compare publication tokens to an independent pair of Rust buffers.
// A refused candidate never changes the last accepted child offsets.
fn check_epochs()->usize {
    let mut s=ledger::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut active=0;
    let mut old=Vec::new();
    let mut generation=0;
    for i in 1..=16384u32 {
        let next=i/107;
        let lengths=(0..i%31).map(|j|(i+31*j)%7).collect::<Vec<_>>();
        let flags=(i>>4)%8;
        let id=s.offer(0,next,flags,&lengths).unwrap();
        assert_eq!(id,i);
        assert_eq!(s.active(0,generation).unwrap(),active);
        let accept=i%7!=0;
        let finish=next+u32::from(i%11==0);
        let ok=accept && finish==next;
        assert_eq!(s.finish(0,id,finish,accept).unwrap(),1+u32::from(ok));
        assert_eq!(s.finish(0,id,finish,true).unwrap(),0);
        if ok {
            active=i;
            generation=next;
            old=lengths;
            let mut handles=[0;8];
            assert!(s.handles(0,id,&mut handles).unwrap());
            let handle=|mask:u32| if flags&mask==0 {0}else{id};
            assert_eq!(handles,[id,id,id,id,handle(1),handle(2),handle(4),handle(4)]);
        }
        assert_eq!(s.active(0,generation).unwrap(),active);
        let mut first=0u64;
        for (j,n) in old.iter().enumerate(){
            assert_eq!(s.span(0,active,j as u32).unwrap(),(first<<32)|*n as u64);
            first+=*n as u64;
        }
        assert_eq!(s.span(0,active,old.len() as u32).unwrap(),u64::MAX);
    }
    16384
}

// The unmodified projection matches the first outlet for a visit,
// and one split placeholder can fill several rows.
fn check_visits()->usize {
    const SPLIT:u64=1<<63;
    for i in 0..16384u32 {
        let n=i%19;
        let lengths=(0..n).map(|j|(i+7*j)%21).collect::<Vec<_>>();
        let mut rows=Vec::new();
        let mut keys=Vec::new();
        for j in 0..n {
            let split=(i+j)%5==0;
            let id=if split {SPLIT+j as u64}else{j as u64};
            let origin=if split {0}else{n-j};
            rows.push(k::CeRoutesVisit{id,origin,pushed:j%2,..Default::default()});
            if (j+i)%3==0 {continue}
            keys.extend([if split {SPLIT}else{id},j as u64+1,i as u64]);
        }
        rows.sort_by_key(|r|r.id);
        let state=[n.into(),0,0,0,0,0,0];
        let mut out=vec![0;rows.len()*4];
        assert!(k::ce_projection_visits(&rows,&state,&lengths,lengths.iter().sum(),&keys,
            &mut vec![0;rows.len()*3],&mut out).unwrap());
        for (j,v) in rows.iter().enumerate(){
            assert_eq!(k::ce_projection_find_visit(&rows,v.id).unwrap(),((v.pushed as u64)<<32)|(j as u64+1));
            let (offset,count)=match v.origin.checked_sub(1) {
                Some(k)=>(lengths[..k as usize].iter().sum(),lengths[k as usize]),
                None=>(0,0)
            };
            let mut bound=(0,0);
            for k in keys.chunks_exact(3){
                if (k[0]==SPLIT && v.id&SPLIT!=0) || k[0]==v.id {
                    bound=(k[1] as u32,k[2] as u32);
                    break
                }
            }
            assert_eq!(out[4*j..4*j+4],[offset,count,bound.0,bound.1]);
        }
    }
    16384
}
