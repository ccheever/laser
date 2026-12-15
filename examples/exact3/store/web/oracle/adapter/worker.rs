let parts=self.parts.as_mut().expect("a layout");
parts.read_stalled.set(false);
let s=&mut self.store;
#[cfg(feature="observe")]
{
    parts.maintenance=if parts.tails.is_some(){Maintenance::TailCount}else{Maintenance::None};
}
let counted=parts.count_tails(s.files.get_mut())?;
#[cfg(any(test,feature="observe"))]
let counted=counted || parts.seed==Seed::JobsBeforeCount;
let mut reply=counted;
let frozen=s.state.frozen.is_some();
let mut job=None;
let mut op=0;
loop{
    op=crate::k::sw_worker_call(op,reply,frozen,force,op==2 && s.freeze_due(),s.pressed,
        op==2 && parts.holding(),op==2 && parts.staging_due(frozen),s.log.end).unwrap();
    let ran=match op{
        1=>return Ok(true),
        2=>{
            let present=s.files.get_mut().present();
            s.requests.finished.retain(|n|crate::k::sw_worker_present(*n,&present).unwrap());
            continue
        }
        3=>{
            #[cfg(feature="observe")]
            {parts.maintenance=Maintenance::Freeze;}
            let last=s.log.number;
            if write::freeze(s)?{parts.frozen_last=Some(last);}
            return Ok(true)
        }
        4=>{
            #[cfg(any(test,feature="observe"))]
            if let (Seed::TwoHolders,Some(j),false)=(parts.seed,parts.flush_job(&s.options),parts.holder_builds()){
                if frozen && j.frozen{return parts.second_holder(s,j).map(|()|true)}
            }
            parts.step(s)
        }
        5=>{
            #[cfg(feature="observe")]
            {parts.maintenance=Maintenance::Staging;}
            return parts.stage(s).map(|()|true)
        }
        6|7=>{
            job=if op==6{parts.flush_job(&s.options)}else{parts.merge_job(&s.options)};
            reply=job.is_some();
            continue
        }
        8=>parts.begin(s,hold::Work::Runs(job.expect("a job"))),
        9=>{reply=parts.values_owed();continue}
        10=>parts.begin(s,hold::Work::Relocation),
        11=>{reply=parts.cleaning_owed();continue}
        12=>parts.begin(s,hold::Work::Cleaning),
        13=>{
            #[cfg(feature="observe")]
            if parts.maintenance==Maintenance::None{parts.maintenance=Maintenance::Idle;}
            s.pressed=false;
            return Ok(!s.requests.finished.is_empty())
        }
        _=>unreachable!()
    };
    parts.unstaged=crate::k::sw_worker_unstaged(parts.unstaged,ran==Err(Refusal::Full)).unwrap();
    return ran.map(|()|true)
}
