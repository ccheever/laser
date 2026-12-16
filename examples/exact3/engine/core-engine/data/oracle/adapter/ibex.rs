    let mut d=[0u64;8];
    let mut out=Vec::new();
    let mut batch=Vec::new();
    let mut reply=None;
    let mut op=ce_bindings::ce_drive_ibex_calls(&mut d,1).unwrap();
    loop {
        let pos=d[4] as usize;
        let value=match op {
            0=>return (out[..d[6] as usize].iter().map(|&v| Verdict::ALL[v as usize]).collect(),d[5]!=0),
            1|3|6=>engine.sync_auth_fence() as u64,
            2=>{
                batch=DataPath::released_calls(engine);
                batch.len() as u64
            },
            4=>DataPath::check_reply_admitted(engine,&batch[pos].capability).is_err() as u64,
            5=>{reply=Some(carrier.answer(&batch[pos]));0},
            7=>exact_engine_api::Engine::deliver(engine,&batch[pos].capability,reply.take().unwrap()) as u64,
            8=>{out.resize(d[6] as usize+1,0);0},
            _=>panic!("carrier protocol error"),
        };
        let serial=d[1];
        let base=d[6];
        op=ce_bindings::ce_drive_ibex_calls_with_fence(&mut d,&mut out[base as usize..],serial,1,base,op,value).unwrap();
    }
}
