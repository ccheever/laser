pub(crate) fn seal_vectors() {
    use crate::space::{case,Fixture,literal};
    use exact_store_api::StoreDirectory;
    let open=|files:&Fixture|crate::WebDirectory::new(files.clone()).open(std::path::Path::new(""),1).unwrap();
    let pack=|data:&[u64]|literal(&data.iter().flat_map(|n|n.to_le_bytes()).collect::<Vec<_>>());
    for i in 0..48 {
        let f=Fixture::new();
        let mut s=open(&f);
        let ready=i&1!=0;
        let dirty=i&2!=0;
        let overlap=i&4!=0;
        let ahead=[40,u32::MAX-1,40,40,40,40][i/8];
        let fault=[0,0,1,2,0,0][i/8];
        s.ahead=ahead;
        if ready{f.bytes.borrow_mut().insert(ahead,vec![]);}
        let live=s.live();
        s.log.end=4097;
        s.log.number=6;
        s.log.through=if dirty{5}else{6};
        s.merge=Some(Rewrite::new(30,2,Job{frozen:false,from:usize::from(!overlap),to:2},[false;2],0));
        s.rows.apply(b"a",Some(b"v"));
        let mut t=run::Tree::default();
        t.index_at=4096;
        s.runs.push(t.run(run::File{number:10,length:4140,checksum:0},(1,1,0,1),0));
        let before=s.written.1;
        let slot=s.slot;
        f.trace.borrow_mut().clear();
        f.fail.set(fault);
        let result=match s.freeze_step(Job::all(1)){
            Ok(Slice::More)=>7,Ok(Slice::Waiting)=>8,Err(Refusal::Full)=>0,Err(_)=>9,_=>unreachable!()
        };
        case("sefreeze",i);
        println!("\treturn sw_test_se_freeze(ready: {ready}, dirty: {dirty}, overlap: {overlap}, ahead: {ahead}, fault: {fault}, live: {live}, slot: {slot}, expect: {result}, kept: {}, written: {}, extent: {}, trace: {})",s.merge.is_some(),s.written.1-before,s.frozen_extent,literal(&f.trace.borrow()));
    }
    for i in 0..64 {
        let f=Fixture::new();
        let mut s=open(&f);
        let frozen=i%2==0;
        let count=4;
        let first=if frozen{0}else{i/2%3};
        let end=if frozen{i/2%5}else{first+2};
        let mut input=vec![];
        let mut policy=vec![];
        s.state.next=40;
        s.state.log=Some(9);
        s.state.frozen=frozen.then_some(8);
        s.state.first=2;
        s.frozen_extent=8192;
        for j in 0..count {
            let mut t=run::Tree::default();
            let length=if i%3==0{4140}else{4140+10000*(j as u64%3)};
            t.index_at=length-44;
            let file=run::File{number:10+j as u32,length,checksum:i as u32+j as u32};
            s.state.runs[j]=Some(file);
            let mut r=t.run(file,(2,1,8,16),0);
            r.counted=if i%5==1{8}else{j as u64};
            r.adjacent.set(if i%5==1{8}else{j as u64+2});
            input.extend([file.number as u64,file.length,file.checksum as u64,r.adjacent.get(),r.counted]);
            policy.extend([length,r.data_bytes(),2,16,8,r.adjacent.get()]);
            s.runs.push(r);
        }
        crate::manifest::write(s.files.get_mut(),s.slot,s.state).unwrap();
        let job=Job{frozen,from:first,to:end};
        s.options.level_bytes=10000;
        s.options.level_ratio=std::num::NonZeroU64::new(2).unwrap();
        s.options.list_runs=if i%4==0{4}else{5};
        let pressure=i%7==0;
        meter::start(|_,_|{});
        s.observe_job(job,pressure);
        let profile=meter::finish();
        let reason=profile.jobs.get(&s.ahead).unwrap().reason;
        let code=["space","memtable","run-limit","join","deletes","level"].iter().position(|v|*v==reason).unwrap();
        let levels:Vec<_>=s.runs[first..end].iter().map(|r|s.level(r)).collect();
        case("sereason",i);
        println!("\treturn sw_test_se_reason(levels: {}, pressed: {pressure}, frozen: {frozen}, limit: {}, code: {code})",literal(&levels),s.options.list_runs);
        let number=if i%11==3{u32::MAX}else if i%4==1{38}else{50};
        s.ahead=number;
        s.begin(7,job);
        let r=if frozen{s.rewrite.as_mut()}else{s.merge.as_mut()}.unwrap();
        case("sebegin",i);
        println!("\treturn sw_test_se_begin(runs: {}, first: {first}, end: {end}, ahead: {number}, file: {}, next: {}, reserve: {})",pack(&policy),r.file,s.ahead,r.reserve);
        let adjacent=i as u64%4;
        let deletes=if i%3==0{8}else{3};
        let flush=i%5==0;
        let last=if i==20{u64::MAX}else{7};
        r.last=last;
        r.adjacent=adjacent;
        r.deletes=deletes;
        r.rows=16;
        r.offset=2400;
        if !flush{r.flushed=r.offset;}
        let file=run::File{number,length:2400,checksum:77};
        let other=frozen && end<=2;
        if other{s.merge=Some(Rewrite::new(31,1,Job{frozen:false,from:2,to:4},[false;2],0));}
        let result=match s.publish_run(frozen,file){
            Err(Refusal::Full)=>0,Ok(()) if s.retired.is_none()=>1,Ok(())=>2,v=>panic!("{i}: {v:?}")
        };
        let mut after=vec![s.state.next as u64,s.state.first,s.state.frozen.unwrap_or(0) as u64];
        if result==2 {
            let r=&s.runs[first];
            after.extend([r.counted,r.adjacent.get()]);
            if other{let m=s.merge.as_ref().unwrap();after.extend([m.job.from as u64,m.job.to as u64])}
            for run in s.state.runs {
                after.extend(run.map_or([0;3],|f|[f.number as u64,f.length,f.checksum as u64]));
            }
            after.extend(s.retired.unwrap().map(|n|n.unwrap_or(0) as u64));
        }
        case("sepublish",i);
        println!("\treturn sw_test_se_publish(input: {}, frozen: {frozen}, first: {first}, end: {end}, file: {number}, last: {last}, flush: {flush}, adjacent: {adjacent}, deletes: {deletes}, other: {other}, result: {result}, after: {})",pack(&input),pack(&after));
    }
}
