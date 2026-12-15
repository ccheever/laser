use crate::{dt_ffi as k,observe,oracle::Oracle,script::{Case,Event}};
use exact_plan::Plan;

pub(crate) struct Shrunk {
    pub case: Case,
    pub observation: Vec<String>,
    pub kept: Vec<usize>,
    pub candidates: usize,
}

fn tags(events:&[Event])->Vec<u32> {
    events.iter().map(|e|match e {
        Event::Tap(_)=>0, Event::Type(..)=>1, Event::Clock(_)=>2,
        Event::TestClock(_)=>3, Event::Land=>4, Event::InputLand=>5,
    }).collect()
}

#[cfg(test)]
fn groups(events:&[Event])->Vec<std::ops::Range<usize>> {
    let mut ends=vec![0;events.len()];
    let n=k::dt_shrink_groups(&tags(events),&mut vec![0;events.len()],&mut ends).unwrap();
    let mut start=0;
    ends[..n as usize].iter().map(|&end| {
        let range=start..end as usize;
        start=range.end;
        range
    }).collect()
}

fn run(mode:u32, plan:Option<&Plan>, case:&Case, observation:&[String], tag:&str,
       predicate:impl Fn(&[String])->bool, mut seen:impl FnMut(&[String]))->Result<Shrunk,String> {
    let tags=tags(&case.events);
    let mut best=vec![0;tags.len()];
    let mut trial=vec![0;tags.len()];
    let mut job=[0;12];
    let mut reply=mode;
    let mut driver=None;
    let mut compiled=None;
    let mut lines=Vec::new();
    let mut retained=observation.to_vec();
    let mut error=None;
    let materialize=|indices:&[u32]| {
        let mut result=case.clone();
        result.events=indices.iter().map(|&i|case.events[i as usize].clone()).collect();
        result
    };
    loop {
        let op=k::dt_shrink(&tags,reply,&mut job,&mut best,&mut trial).unwrap();
        let candidate=&trial[..job[6] as usize];
        reply=match op {
            0=>{
                let result=if mode==12 { candidate } else { &best[..job[5] as usize] };
                return Ok(Shrunk {
                    case:materialize(result),
                    observation:if mode==12 { lines } else { retained },
                    kept:result.iter().map(|&i|i as usize).collect(),
                    candidates:((job[10] as u64)<<32 | job[9] as u64) as usize,
                })
            }
            1=>{
                let p=plan.or(compiled.as_ref()).unwrap();
                let (d,boot)=observe::Driver::new(p.clone(),Oracle::for_case(p,&materialize(candidate)));
                driver=Some(d);
                lines=boot;
                0
            }
            2=>{
                let step=driver.as_mut().unwrap().step(&case.events[job[11] as usize]);
                let delivered=crate::settle::delivered(&step);
                lines.extend(step);
                delivered.into()
            }
            3=>{
                drop(driver.take());
                seen(&lines);
                predicate(&lines).into()
            }
            4=>{
                compiled=crate::compile(&materialize(candidate)).ok();
                compiled.is_some().into()
            }
            5=>{
                drop(driver.take());
                match crate::check(vec![materialize(candidate)],1,tag) {
                    Err(e)=>{error=Some(e); 2}
                    Ok(mut result)=>{
                        let outcome=result.remove(0);
                        if let Some((rust,_))=&outcome.observations {seen(rust)}
                        matches!(outcome.verdict,crate::Verdict::Diverge{..}).into()
                    }
                }
            }
            6=>{retained=std::mem::take(&mut lines); 0}
            7=>return Err(error.unwrap()),
            _=>unreachable!(),
        }
    }
}

pub(crate) fn runner(plan:&Plan,case:&Case,observation:&[String],predicate:impl Fn(&[String])->bool,
                     seen:impl FnMut(&[String]))->Shrunk {
    run(10,Some(plan),case,observation,"",predicate,seen).unwrap()
}

pub(crate) fn divergence(case:&Case,tag:&str,seen:impl FnMut(&[String]))->Result<(Case,usize),String> {
    let result=run(11,None,case,&[],tag,|_|unreachable!(),seen)?;
    Ok((result.case,result.candidates))
}

#[cfg(test)]
fn normalize(plan:&Plan,case:&mut Case)->(Vec<String>,Vec<usize>) {
    let result=run(12,Some(plan),case,&[],"",|_|unreachable!(),|_|unreachable!()).unwrap();
    *case=result.case;
    (result.observation,result.kept)
}
