use super::*;
use std::{sync::Mutex,thread};
pub(super) fn cargo(jobs:Option<usize>)->std::process::Command{
    let mut command=crate::tool_command("cargo");
    let value=ci::write(|dst|ci::at_catalogue_cargo(jobs.is_some(),jobs.unwrap_or_default() as u64,dst));
    if !value.is_empty(){command.env("CARGO_BUILD_JOBS",value);}
    command
}
pub(super) fn job_limit()->Result<usize>{
    let cores=thread::available_parallelism().map_err(|error| Failure::environment(format!("cannot count Apple build cores: {error}")))?.get();
    let value=std::env::var_os("CARGO_BUILD_JOBS");
    let raw=value.as_ref().map_or(&[][..],|s|s.as_encoded_bytes());
    limit(ci::at_catalogue_limit(cores as u64,value.is_some(),raw).unwrap())
}
fn limit(n:u64)->Result<usize>{
    if n==0 {return Err(Failure::environment(ci::write(|dst|ci::at_catalogue_literal(3,dst))))}
    Ok(n as usize)
}
pub(super) fn jobs_for(cores:usize,value:&str)->Result<usize>{
    limit(ci::at_catalogue_jobs(cores as u64,value.as_bytes()).unwrap())
}
pub(super) fn run<T:Send>(entries:&[Entry],jobs:usize,execute:impl Fn(&Entry,usize)->Result<T>+Sync)->Result<Vec<T>>{
    let mut names=Vec::new();
    let mut ends=Vec::new();
    for entry in entries {
        if jobs!=1 && entries.len()>1 {names.extend_from_slice(entry.recipe_directory()?.as_encoded_bytes());}
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let mut state=vec![0;5*entries.len()+2];
    let workers=ci::at_catalogue_schedule(jobs as u64,&names,&ends,&mut state).unwrap();
    assert_ne!(workers,u32::MAX);
    let queue=Mutex::new(state);
    let work=|worker:u32|->Result<Vec<T>>{
        let share=ci::at_catalogue_share(jobs as u64,workers,worker).unwrap();
        let next=|failed|ci::at_catalogue_next(worker,failed,&mut queue.lock().unwrap()).unwrap();
        let mut results=Vec::new();
        loop {
            let index=next(false);
            if index==0{return Ok(results)}
            results.push(execute(&entries[index as usize-1],share as usize).inspect_err(|_|{next(true);})?);
        }
    };
    if workers==1{return work(0)}
    thread::scope(|scope|{
        let threads:Vec<_>=(0..workers).map(|worker|{
            let work=&work;
            scope.spawn(move||work(worker))
        }).collect();
        let mut results=Vec::new();
        for t in threads{results.extend(t.join().unwrap()?);}
        Ok(results)
    })
}
