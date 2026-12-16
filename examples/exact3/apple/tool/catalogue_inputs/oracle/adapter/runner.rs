use super::*;
use std::{sync::Mutex,thread};
pub(super) fn cargo(jobs:Option<usize>)->std::process::Command{
    let mut command=crate::tool_command("cargo");
    let value=ci::write(|dst|ci::at_catalogue_cargo(jobs.is_some(),jobs.unwrap_or_default() as u64,dst));
    if !value.is_empty(){command.env("CARGO_BUILD_JOBS",value);}
    command
}
pub(super) fn core_error(error: std::io::Error) -> Failure {
    Failure::environment(ci::write(|dst|ci::at_catalogue_core_error(error.to_string().as_bytes(),dst)))
}
pub(super) fn job_limit()->Result<usize>{
    let cores=thread::available_parallelism().map_err(core_error)?.get();
    let value=std::env::var_os("CARGO_BUILD_JOBS");
    let raw=value.as_ref().map_or(&[][..],|s|s.as_encoded_bytes());
    limit(ci::at_catalogue_limit(cores as u64,value.is_some(),raw).unwrap())
}
fn limit(n:u64)->Result<usize>{
    if n==0 {return Err(Failure::environment(ci::write(|dst|ci::at_catalogue_literal(3,dst))))}
    Ok(n as usize)
}
pub(super) fn jobs_for(cores:usize,value:&str)->Result<usize>{
    let mut out = [0];
    if ci::at_catalogue_job_value(cores as u64, value.as_bytes(), &mut out).unwrap() {
        return Ok(out[0] as usize);
    }
    limit(0)
}
pub(super) fn run<T:Send>(entries:&[Entry],jobs:usize,execute:impl Fn(&Entry,usize)->Result<T>+Sync)->Result<Vec<T>>{
    Ok(indexed(entries,jobs,|_,entry,jobs|execute(entry,jobs))?.into_iter().map(|(_,v)|v).collect())
}

struct EntryLoans {
    entries:Vec<ci::AtCatalogueEntry>, dirs:Vec<ci::AtRecipeDirectory>, bytes:Vec<u8>,
}
impl EntryLoans {
    fn new(entries:&[Entry],grouping:bool)->Result<Self>{
        let mut bytes=Vec::new();
        let mut cuts=Vec::new();
        let mut counts=Vec::new();
        for entry in entries {
            let args=entry_words(entry);
            let base=bytes.len();
            counts.push(args.len().try_into().unwrap());
            cuts.push(0);
            for arg in args.iter(){
                bytes.extend_from_slice(arg.as_bytes());
                cuts.push((bytes.len()-base).try_into().unwrap());
            }
        }
        let mut rows=vec![Default::default();entries.len()];
        let mut dirs=vec![Default::default();entries.len()];
        match ci::at_catalogue_entries(&bytes,&cuts,&counts,grouping,&mut rows,&mut dirs).unwrap(){
            4=>Ok(Self{entries:rows,dirs,bytes}),
            1=>Err("archive recipe lacks its directory".into()),
            2=>Err("archive recipe lacks its name".into()),
            _=>Err("invalid archive entry".into()),
        }
    }
    fn name(&self,i:usize)->&str {
        let span=self.dirs[i].name;
        std::str::from_utf8(&self.bytes[span.start as usize..][..span.length as usize]).unwrap()
    }
}
pub(super) fn directory(entry:&Entry)->Result<(usize,String)>{
    let single=EntryLoans::new(std::slice::from_ref(entry),true)?;
    Ok((single.dirs[0].argument as usize,single.name(0).to_owned()))
}

pub(super) fn indexed<T:Send>(entries:&[Entry],jobs:usize,execute:impl Fn(u32,&Entry,usize)->Result<T>+Sync)->Result<Vec<(u32,T)>>{
    static GENERATION:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
    let generation=GENERATION.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    let mut names=Vec::new();
    let mut ends=Vec::new();
    let needs=ci::at_catalogue_needs_directory(jobs as u64,entries.len().try_into().unwrap()).unwrap();
    let loans=EntryLoans::new(entries,needs)?;
    for i in 0..entries.len() {
        if needs {names.extend_from_slice(loans.name(i).as_bytes());}
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let mut state=vec![0;5*entries.len()+2];
    let workers=ci::at_catalogue_schedule(jobs as u64,&names,&ends,&mut state).unwrap();
    assert_ne!(workers,u32::MAX);
    let rows = vec![ci::AtCiReceipt::default(); entries.len()];
    let outputs: Vec<Option<Result<T>>> = (0..entries.len()).map(|_| None).collect();
    let queue = Mutex::new((state, rows, outputs));
    let work = |worker: u32| {
        let share = ci::at_catalogue_share(jobs as u64, workers, worker).unwrap();
        loop {
            let ticket = ci::at_catalogue_next(worker, false, &mut queue.lock().unwrap().0).unwrap();
            if ticket == 0 { return; }
            let slot = ticket as usize - 1;
            let mut tasks=[Default::default()];
            let entry=loans.entries[slot].archive;
            let op=ci::at_catalogue_claim(generation,ticket as u64,worker,entry,share,workers>1,&mut tasks).unwrap();
            let (value,status)=if op==4 {
                // The provider refuses a zero share. Rust's one-group
                // fixture still calls its serial closure with zero.
                assert_eq!((workers,share),(1,0));
                let v=execute(entry,&entries[slot],0);
                let status=if v.is_ok(){1}else{2};
                (v,status)
            }else{
                assert_eq!(op,19);
                let sent=tasks[0].request;
                let v=execute(sent.handle,&entries[sent.handle as usize],sent.count as usize);
                let mut result=[u32::MAX];
                let status=ci::at_catalogue_reply(sent.generation,sent.sequence,sent.handle,entry,
                    i32::from(v.is_err()),&mut tasks,&mut result).unwrap();
                assert!(matches!(status,1..=3));
                assert_eq!(result[0],entry);
                (v,status)
            };
            let mut guard = queue.lock().unwrap();
            let (state, rows, outputs) = &mut *guard;
            if status==3 {assert_eq!(ci::at_catalogue_next(worker,true,state).unwrap(),0);}
            let status=ci::at_catalogue_complete(worker,ticket,status==1,state,rows).unwrap();
            assert_ne!(status,0);
            outputs[slot] = Some(value);
            if status == 2 { return; }
        }
    };
    if workers == 1 {
        work(0);
    } else {
        thread::scope(|scope| {
            for worker in 0..workers {
                let work = &work;
                scope.spawn(move || work(worker));
            }
        });
    }
    let (_,rows,mut outputs)=queue.into_inner().unwrap();
    let mut order=vec![0;entries.len()];
    let n=ci::at_catalogue_publish(workers,&rows,&mut order).unwrap();
    assert_ne!(n,-4294967296);
    if n<0 { return Err(outputs[(-n) as usize-1].take().unwrap().err().unwrap()); }
    order[..n as usize].iter().map(|slot|{let i=*slot as usize-1; outputs[i].take().unwrap().map(|v|(rows[i].owner,v))}).collect()
}
