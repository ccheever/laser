pub(crate) fn routes<F: FileLayer + FileInventory, L>(
    store: &WebStore<F, L>,
    owed: bool,
) -> (Option<Job>, Option<Job>) {
    store.routed(owed)
}

pub(crate) fn maint_vectors() {
    use crate::space::{case,Fixture,literal};
    use exact_store_api::StoreDirectory;
    let open=|files:&Fixture|crate::WebDirectory::new(files.clone()).open(std::path::Path::new(""),1).unwrap();
    let packed=|vals:&[u32]|literal(&vals.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>());
    for i in 0..96 {
        let f=Fixture::new();
        let mut s=open(&f);
        let count=i%12;
        let retired=(i/3)%9;
        let cursor=i*7%count.max(1);
        let mut mask=0;
        for j in 0..count {
            let file=20+j as u32;
            s.requests.finished.push(file);
            if (i/12+j*3)%5<2 {
                f.bytes.borrow_mut().insert(file,vec![]);
                mask|=1u32<<j;
            }
        }
        let fault=if i%7==3 && count>0{20+(cursor+1)%count}else{0};
        f.fault.set(Some(fault as u32));
        s.finished_cursor=cursor;
        f.calls.borrow_mut().clear();
        let failed=s.prune_finished(retired).is_err();
        case("mtprune",i);
        println!("\treturn sw_test_mt_prune(count: {count}, retired: {retired}, cursor: {cursor}, mask: {mask}, fault: {fault}, failed: {failed}, probes: {}, after: {}, next: {})",packed(&f.calls.borrow()),packed(&s.requests.finished),s.finished_cursor);
    }
    for i in 0..16 {
        let f=Fixture::new();
        let mut s=open(&f);
        let ahead=[44,u32::MAX-2,u32::MAX-1,u32::MAX][i/4];
        s.ahead=ahead;
        if i&1!=0{s.rewrite=Some(Rewrite::new(30,1,Job::all(0),[false;2],0))}
        if i&2!=0{s.merge=Some(Rewrite::new(31,1,Job{frozen:false,from:0,to:0},[false;2],0))}
        s.ask();
        case("mtask",i);
        println!("\treturn sw_test_mt_ask(rewrite: {}, merge: {}, ahead: {ahead}, want: {})",if i&1!=0{30}else{0},if i&2!=0{31}else{0},packed(&s.requests.needed));
    }
    for i in 0..12 {
        let f=Fixture::new();
        let mut s=open(&f);
        let now=s.charge(s.log.end,0,0,false)[0];
        let limit=[None,Some(now-1),Some(now),Some(now+10000)][i%4];
        f.limit.set(limit);
        s.ask_allowance().unwrap();
        if i>=4 {
            s.quota.retire(8,16000);
            if i>=8{f.bytes.borrow_mut().insert(8,vec![42;16000]);}
        }
        let result=match s.short().unwrap(){None=>0,Some(Slice::Waiting)=>2,Some(Slice::Full)=>3,_=>unreachable!()};
        let mut asked=true;
        let fits=s.fits([now,0],&mut asked).unwrap();
        let awaits=s.awaits_removal(now);
        case("mtshort",i);
        println!("\treturn sw_mt_short(fits: {fits}, awaits: {awaits})=={result}");
    }
    for i in 0..80 {
        let f=Fixture::new();
        let mut s=open(&f);
        let mode=i%16;
        let force=i/16==1 || i/16==3;
        let retired=mode==1 || mode==2;
        let rewrite=mode==2 || mode==3 || mode==4;
        let merging=mode==4 || mode==5 || mode==6 || mode==12;
        let written=mode==6 || mode==4;
        s.pressed=matches!(mode,0|7|9|10|12|15);
        s.ahead=if mode==10{u32::MAX-1}else{44};
        if matches!(mode,3|4|5|6|7|8|11|13){s.log.end=8192;}
        if matches!(mode,9|10|11|12|13|14|15) {
            for j in 0..3 {
                let mut tree=run::Tree::default();
                tree.index_at=4096;
                let file=run::File{number:10+j,length:4140,checksum:0};
                s.runs.push(tree.run(file,(4,1,0,8),0));
            }
        }
        if retired {s.retired=Some([Some(22);FORMAT_RUNS+1])}
        if rewrite{s.rewrite=Some(Rewrite::new(30,1,Job::all(0),[false;2],0))}
        if merging{
            let mut r=Rewrite::new(if written{u32::MAX}else{31},1,Job{frozen:false,from:0,to:0},[false;2],0);
            r.reserve=1;
            if written{r.pending.clear();r.stage=Stage::Ready{checksum:0}}
            s.merge=Some(r);
        }
        if i>=32 && i<64 {f.limit.set(Some(1));}
        let (ahead,work,owed)=(s.ahead,s.owes_work(),s.owed());
        let (flush,merge)=s.routed(force||owed);
        let dirty=flush.is_some() || merge.is_some();
        let next=f.limit.get();
        s.ask_allowance().unwrap();
        let (fresh_f,fresh_m)=s.routed(force||owed);
        let fresh=u32::from(fresh_f.is_some())+2*u32::from(fresh_m.is_some());
        let short=s.short().unwrap().is_some();
        f.limit.set(None);
        s.ask_allowance().unwrap();
        f.limit.set(next);
        let pressured=s.pressed;
        f.calls.borrow_mut().clear();
        f.asked.set(0);
        let result=s.step(force);
        let asked=f.asked.get();
        let last=f.calls.borrow().last().copied();
        let action=match result {
            Ok(Slice::Idle) if !s.requests.finished.is_empty()=>1,
            Ok(Slice::Idle) if pressured && !s.pressed=>0,
            Ok(Slice::Idle) if !work && !force=>0,
            Ok(Slice::Idle)=>11,
            Ok(Slice::Waiting) if last==Some(30)=>3,
            Ok(Slice::Waiting) if last==Some(31)=>2,
            Ok(Slice::Waiting)=>6,
            Ok(Slice::More) if retired=>1,
            Ok(Slice::More)=>9,
            Ok(Slice::Full) if fresh_f.is_some()=>6,
            Ok(Slice::Full)=>8,
            Err(Refusal::Full) if written=>2,
            Err(Refusal::Full)=>10,
            Err(e)=>panic!("{i}: {e:?}"),
        };
        case("mtstep",i);
        println!("\treturn sw_test_mt_step(force: {force}, work: {work}, retired: {retired}, rewrite: {rewrite}, merging: {merging}, written: {written}, owed: {owed}, dirty: {dirty}, ahead: {ahead}, asked: {asked}, fresh: {fresh}, short: {short}, action: {action})");
    }
}
include!("rewrite_vectors.rs");
include!("seal_vectors.rs");
include!("turn_vectors.rs");
