pub(crate) fn turn_vectors() {
    use crate::space::{case,Fixture,literal};
    use exact_store_api::StoreDirectory;
    let open=|files:&Fixture|crate::WebDirectory::new(files.clone()).open(std::path::Path::new(""),1).unwrap();
    let slice=|step:Result<Slice,Refusal>|match step{Ok(v)=>v as u32,Err(Refusal::Full)=>4,Err(_)=>5};
    for i in 0..48 {
        let f=Fixture::new();
        let mut s=open(&f);
        let mode=i%8;
        let flush=i&8!=0;
        let offset=if mode==3 || mode==4{16}else{0};
        let ready=mode==5;
        let file=if ready{u32::MAX}else{40};
        let size=if mode==6{1}else{0};
        if mode!=1{f.bytes.borrow_mut().insert(file,vec![0;size]);}
        if mode!=0{
            let mut r=Rewrite::new(file,1,Job{frozen:flush,from:0,to:0},[false;2],0);
            r.offset=offset;
            if offset!=0 || ready{r.pending.clear();}
            if ready{r.stage=Stage::Ready{checksum:17};}
            *(if flush{&mut s.rewrite}else{&mut s.merge})=Some(r);
        }
        let budget=if i<16{7}else if i<32{16}else{100};
        s.options.slice_bytes=budget;
        let fault=if mode==4{1}else if mode==7{3}else{0};
        f.fail.set(fault);
        f.calls.borrow_mut().clear();
        let before=s.written.1;
        let result=slice(s.job_step(flush));
        let next=if flush{&s.rewrite}else{&s.merge}.as_ref().map_or(0,|r|r.offset);
        case("turnjob",i);
        println!("\treturn sw_test_turn_job(present: {}, offset: {offset}, written: {ready}, exists: {}, size: {size}, fault: {fault}, next: {next}, charge: {}, result: {result}, probes: {})",mode!=0,mode!=1,s.written.1-before,literal(&f.calls.borrow().iter().map(|n|*n as u8).collect::<Vec<_>>()));
    }
    for i in 0..16 {
        let f=Fixture::new();
        let mut s=open(&f);
        let req=(i/4) as u32;
        let stopped=i&1!=0;
        let fail=i&2!=0;
        if stopped{s.stopped=Some(Refusal::Full);}
        if fail{f.fail.set(3)}
        s.log.end=4097;
        s.pressed=true;
        let first=match req{
            0=>s.claim().is_err(),
            1|2=>s.maintenance_step(req==2).is_err(),
            _=>s.maintain_flushing_log().is_err()
        };
        let held=s.stopped.is_some();
        f.fail.set(0);
        f.calls.borrow_mut().clear();
        let second=s.claim().is_err();
        case(if req==0{"turnclaim"}else{"turnfail"},i);
        println!("\treturn sw_test_turn_failure(req: {req}, stopped: {stopped}, faulted: {fail}, first: {first}, held: {held}, second: {second}, probes: {})",f.calls.borrow().len());
    }
    for i in 0..12 {
        let f=Fixture::new();
        let mut s=open(&f);
        s.log.end=if i%3==0{4096}else{4097};
        if i%3==2{f.bytes.borrow_mut().insert(s.ahead,vec![]);}
        if i&4!=0{
            f.limit.set(Some(1));
            s.ask_allowance().unwrap();
        }
        if i>=8{s.retired=Some([None;FORMAT_RUNS+1])}
        let before=s.log.end;
        let result=match s.maintain_flushing_log(){
            Ok(true)=>9,Ok(false)=>10,Err(Refusal::Full)=>8,Err(_)=>6
        };
        let mut t=open(&Fixture::new());
        t.log.end=before;
        if i%3==2{t.files.get_mut().bytes.borrow_mut().insert(t.ahead,vec![]);}
        if i&4!=0{
            t.files.get_mut().limit.set(Some(1));
            t.ask_allowance().unwrap();
        }
        if i>=8{t.retired=Some([None;FORMAT_RUNS+1])}
        let step=slice(t.step(before>4096));
        case("turnforce",i);
        println!("\treturn sw_test_turn_force(before: {before}, after: {}, step: {step}, result: {result}, held: {})",s.log.end,s.stopped.is_some());
    }
}
