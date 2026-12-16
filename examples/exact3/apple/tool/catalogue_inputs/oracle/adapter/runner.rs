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
    let mut names=Vec::new();
    let mut ends=Vec::new();
    let needs=ci::at_catalogue_needs_directory(jobs as u64,entries.len().try_into().unwrap()).unwrap();
    for entry in entries {
        if needs {names.extend_from_slice(entry.recipe_directory()?.as_encoded_bytes());}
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
            let value = execute(&entries[slot], share as usize);
            let mut guard = queue.lock().unwrap();
            let (state, rows, outputs) = &mut *guard;
            let status = ci::at_catalogue_complete(worker,ticket,value.is_ok(),state,rows).unwrap();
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
    order[..n as usize].iter().map(|slot|outputs[*slot as usize-1].take().unwrap()).collect()
}
