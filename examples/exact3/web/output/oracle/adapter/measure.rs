    let (sizes,_,total)=schedule(&blobs,Measure::ExactBrotli)?;
    // The original test's return type is a BTreeMap.
    Ok((blobs.into_iter().zip(sizes).map(|((id,_),n)|(id,n as usize)).collect(),total as usize))
}
pub(crate) fn schedule(blobs:&[(String,&[u8])],policy:Measure)->Result<(Vec<u64>,u64,u64),Box<Diagnostic>>{
    let (ids,ends)=crate::output::pack(blobs.iter().map(|x|x.0.as_str()));
    let raw:Vec<_>=blobs.iter().map(|x|x.1.len() as u64).collect();
    let mut jobs=vec![0;blobs.len()];
    let mut totals=[0;2];
    let available=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1);
    let n=web_output_k::web_measure_brotli_parallel(&ids,&ends,&raw,policy as u32,available.try_into().unwrap(),&mut jobs,&mut totals).unwrap();
    jobs.truncate(usize::try_from(n).unwrap());
    let threads=totals[1] as u32;
    let shared=Mutex::new((vec![0;3+threads as usize],vec![0;jobs.len()],None));
    let worker=|id| {
        let mut done=0;
        let mut completion:Result<usize,Box<Diagnostic>>=Ok(0);
        loop {
            let next={
                let mut lock=shared.lock().unwrap();
                let (state,counts,err)=&mut *lock;
                let cmd=web_output_k::web_output_step(id,done,completion.is_err(),
                    completion.as_ref().copied().unwrap_or_default() as u64,state,counts).unwrap();
                match cmd {
                    -2=>{*err=completion.err();return},
                    -3|0=>return,
                    1.. =>cmd as u32,
                    _=>panic!("invalid measurement completion"),
                }
            };
            done=next;
            completion=brotli_bytes(blobs[jobs[next as usize-1] as usize].1);
        }
    };
    if threads==1 {worker(0)}
    else if threads>1 {std::thread::scope(|scope|{
        for id in 0..threads {let invoke=&worker;scope.spawn(move ||invoke(id));}
    })}
    let (state,counts,error)=shared.into_inner().unwrap();
    if let Some(e)=error{return Err(e)}
    assert_eq!(state[1] as usize,jobs.len());
    let mut result=vec![0;blobs.len()];
    let m=web_output_k::web_output_collect(&ids,&ends,&jobs,&counts,policy as u32,&mut result).unwrap();
    assert_eq!(m,blobs.len() as i64);
    Ok((result,n as u64,totals[0]))
}

fn codec_error(config:bool,e:impl ToString)->Box<Diagnostic>{
    let detail=e.to_string();
    let render=|help|String::from_utf8(crate::output::bytes(|dst|
        web_output_k::web_output_codec_error(config,help,detail.as_bytes(),dst))).unwrap();
    refusal(IO,render(false),render(true)).into()
}
