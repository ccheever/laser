use delivery_k::trust as k;
fn verify_threshold(role_name:&'static str,role:&RoleKeys,env:&Envelope<'_>,verifier:&dyn Ed25519Verifier,max_checks:usize,counter:&mut usize)->Result<(),TrustError>{
    let mut keys=vec![];
    for key in &role.keys {keys.extend(key.key_id.as_bytes());}
    let mut entries=vec![];
    for sig in &env.signatures {entries.extend(sig.key_id.as_bytes());entries.extend(sig.signature);}
    let mut cur=[0;7];
    let mut result=false;
    loop {
        match k::del_threshold(&keys,&entries,role.threshold.into(),max_checks.try_into().unwrap_or(u32::MAX),&mut cur,result).unwrap(){
            0=>return Ok(()),
            1=>{
                *counter+=1;
                result=verifier.verify(&role.keys[cur[5] as usize].public_key,env.payload.as_bytes(),&env.signatures[cur[6] as usize].signature);
            },
            2=>return Err(TrustError::InsufficientSignatures{role:role_name,valid:cur[3] as usize,required:role.threshold as usize}),
            3=>return Err(TrustError::WorkBoundExceeded{checks:cur[4] as usize+1,max:max_checks.min(16)}),
            _=>return Err(TrustError::InvalidPolicy{detail:"invalid verification input"}),
        }
    }
}
fn clock(t:Option<u64>,time_floor:u64,steps:usize)->Result<u64,TrustError>{
    let now=t.unwrap_or_default();
    match k::del_trust_clock(t.is_some(),now,time_floor,steps as u64).unwrap(){
        0=>Ok(now),
        1=>Err(TrustError::ClockUnavailable),
        2=>Err(TrustError::ClockRollback{now,time_floor}),
        _=>Err(TrustError::ChainTooLong{steps,max:MAX_ROOT_STEPS}),
    }
}
fn version(current:u64,got:u64,rotating:bool)->Result<(),TrustError>{
    match k::del_trust_version(current,got,rotating).unwrap(){
        0=>Ok(()),1=>Err(TrustError::VersionJump{expected:current+rotating as u64,got}),
        _=>Err(TrustError::InvalidPolicy{detail:"root version overflow"}),
    }
}
fn role_time(kind:u32,root:&RootMetadata,issued_at:u64,expires_at:u64,now:u64,after:bool)->Result<(),TrustError>{
    let (auto,age)=match root.freshness {
        FreshnessPolicy::Automated{max_age_secs}=>(true,max_age_secs),
        FreshnessPolicy::SignedHead{max_age_secs}=>(false,max_age_secs),
    };
    let role=["","root","targets","timestamp"][kind as usize];
    match k::del_trust_role(kind,issued_at,expires_at,now,age,root.max_targets_validity,auto,after).unwrap(){
        0=>Ok(()),
        1=>Err(TrustError::FutureTimestamp{role,issued_at,now}),
        2=>Err(TrustError::ValidityExceedsPolicy{role,span:expires_at-issued_at,max:match (kind,auto){
            (3,_)=>age,(_,true)=>root.max_targets_validity,_=>age.min(root.max_targets_validity)}}),
        _=>Err(match kind {
            1=>TrustError::RootExpired{version:root.version,expires_at,now},
            2=>TrustError::TargetsExpired{expires_at,now},
            _=>TrustError::TimestampExpired{expires_at,now},
        })
    }
}
fn epoch(state:&mut TrustState,root:&RootMetadata,rotating:bool)->bool{
    let old=state.timestamp_floor_keys.as_deref().unwrap_or_default().concat();
    let keys=root.timestamp.keys.iter().map(|k|k.key_id.as_str()).collect::<String>();
    let mut output=[0;2048];
    let n=k::del_trust_epoch(old.as_bytes(),keys.as_bytes(),state.timestamp_floor_keys.is_some(),rotating,false,state.timestamp_seq_floor,&mut output).unwrap();
    state.timestamp_floor_keys=(n!=255).then(||output[..(n as usize%256)*64].chunks(64).map(|b|String::from_utf8(b.to_vec()).unwrap()).collect());
    n>255
}
pub fn verify_root_self_signature(bytes:&[u8],now_opt:Option<u64>,verifier:&dyn Ed25519Verifier,policy:VerifierPolicy)->Result<RootMetadata,TrustError>{
    let now=clock(now_opt,0,0)?;
    let (env,root)=parse_root(bytes)?;
    role_time(1,&root,root.issued_at,root.expires_at,now,false)?;
    verify_threshold("root-self",&root.root,&env,verifier,policy.max_sig_checks_per_role,&mut 0)?;
    role_time(1,&root,root.issued_at,root.expires_at,now,true)?;
    Ok(root)
}
pub fn verify_root_chain(state:&TrustState,time:Option<u64>,chain:&[&[u8]],verifier:&dyn Ed25519Verifier,policy:VerifierPolicy)->Result<VerifiedRoot,UpdateError>{
    let mut job=[0,0,state.time_floor,0];
    let mut current=None;
    let mut next=None;
    let mut snapshot=state.clone();
    let mut checks=0;
    let mut op=0;
    let mut error=None;
    let mut now=0;
    let mut issued=0;
    loop {
        op=k::del_chain(&mut job,op,error.is_some(),chain.len() as u64,now,issued,checks as u64).unwrap();
        let index=job[1] as usize;
        snapshot.time_floor=job[2];
        if op==12 {return Ok(VerifiedRoot{next_state:snapshot,root:current.unwrap(),rotated:index!=0,
            counts:VerificationCounts{root_steps:index,root_sig_checks:job[3] as usize,total_sig_checks:job[3] as usize}})}
        if op==13 {return Err(UpdateError{rotated_root:(index!=0).then(||Box::new(snapshot)),error:error.unwrap()})}
        error=(||->Result<(),TrustError>{
            match op {
                1=>now=clock(time,state.time_floor,chain.len())?,
                2=>current=Some(parse_root(&state.root_bytes)?.1),
                3=>{
                    let r=current.as_ref().unwrap();
                    check_domain_channel(&state.domain,&state.channel,&r.domain,&r.channel)?;
                    version(state.root_version,r.version,false)?;
                },
                4=>{checks=0;next=Some(parse_root(chain[index])?);}
                5=>{let r=&next.as_ref().unwrap().1;check_domain_channel(&state.domain,&state.channel,&r.domain,&r.channel)?;}
                6=>version(current.as_ref().unwrap().version,next.as_ref().unwrap().1.version,true)?,
                7=>{let r=&next.as_ref().unwrap().1;role_time(1,r,r.issued_at,r.expires_at,now,false)?;}
                8=>verify_threshold("root-prev",&current.as_ref().unwrap().root,&next.as_ref().unwrap().0,verifier,policy.max_sig_checks_per_role,&mut checks)?,
                9=>{let (env,r)=next.as_ref().unwrap();verify_threshold("root-next",&r.root,env,verifier,policy.max_sig_checks_per_role,&mut checks)?;}
                10=>{
                    let (_,r)=next.take().unwrap();
                    issued=r.issued_at;
                    epoch(&mut snapshot,&r,true);
                    snapshot.root_version=r.version;
                    snapshot.root_bytes=chain[index].to_vec();
                    current=Some(r);
                },
                11=>{let r=current.as_ref().unwrap();role_time(1,r,r.issued_at,r.expires_at,now,true)?;}
                _=>unreachable!(),
            }
            Ok(())
        })().err();
    }
}
pub fn verify_release(verified:&VerifiedRoot,time:Option<u64>,timestamp:Option<&[u8]>,targets:&[u8],verifier:&dyn Ed25519Verifier,policy:VerifierPolicy)->Result<VerifiedOutcome,TrustError>{
    let root=&verified.root;
    let automated=matches!(root.freshness,FreshnessPolicy::Automated{..});
    let mut snapshot=verified.next_state.clone();
    let mut job=[0,snapshot.time_floor,0];
    let mut counts=verified.counts;
    let mut ts=None;
    let mut target:Option<(Envelope,TargetsMetadata)>=None;
    let (mut now,mut issued,mut expires)=(0,0,0);
    let mut error=None;
    let mut op=0;
    loop {
        op=k::del_release(&mut job,op,error.is_some(),automated,now,issued,expires).unwrap();
        if op==16 {
            snapshot.time_floor=job[1];
            let mut warnings=Vec::new();
            if job[2]!=0 {warnings.push("signed-head validity exceeds 30-day default window");}
            return Ok(VerifiedOutcome{targets_sha256:snapshot.targets_sha256,next_state:snapshot,
                root:root.clone(),targets:target.unwrap().1,counts,warnings})
        }
        if op==17 {return Err(error.unwrap());}
        error=(||->Result<(),TrustError>{
            match op {
                1=>now=clock(time,snapshot.time_floor,0)?,
                2=>role_time(1,root,root.issued_at,root.expires_at,now,true)?,
                3=>ts=Some(parse_timestamp(timestamp.ok_or(TrustError::TimestampRequired)?)?),
                4=>{
                    let t=&ts.as_ref().unwrap().1;
                    issued=t.issued_at;
                    expires=t.expires_at;
                    check_domain_channel(&snapshot.domain,&snapshot.channel,&t.domain,&t.channel)?;
                },
                5|7=>role_time(3,root,issued,expires,now,op==7)?,
                6=>verify_threshold("timestamp",&root.timestamp,&ts.as_ref().unwrap().0,verifier,policy.max_sig_checks_per_role,&mut counts.total_sig_checks)?,
                8=>{
                    let seq=ts.as_ref().unwrap().1.timestamp_seq;
                    let floor=snapshot.timestamp_seq_floor;
                    let sha=sha256_bytes(timestamp.unwrap());
                    let disjoint=epoch(&mut snapshot,root,false);
                    match k::del_trust_pin(true,disjoint,snapshot.timestamp_sha256.is_some(),false,snapshot.timestamp_sha256==Some(sha),seq,floor).unwrap(){
                        1=>return Err(TrustError::TimestampRollback{seq,floor}),
                        2=>return Err(TrustError::ImmutableConflict{seq}),
                        _=>{}
                    }
                    snapshot.timestamp_seq_floor=seq;
                    snapshot.timestamp_sha256=Some(sha);
                },
                9=>target=Some(parse_targets(targets)?),
                10=>{
                    let t=&target.as_ref().unwrap().1;
                    issued=t.issued_at;
                    expires=t.expires_at;
                    check_domain_channel(&snapshot.domain,&snapshot.channel,&t.domain,&t.channel)?;
                },
                11|13=>role_time(2,root,issued,expires,now,op==13)?,
                12=>verify_threshold("targets",&root.targets,&target.as_ref().unwrap().0,verifier,policy.max_sig_checks_per_role,&mut counts.total_sig_checks)?,
                14=>{
                    let seq=target.as_ref().unwrap().1.sequence;
                    let sha=sha256_bytes(targets);
                    let seq_ok=ts.as_ref().is_some_and(|(_,t)|t.targets_sequence==seq);
                    let hash_ok=ts.as_ref().is_some_and(|(_,t)|t.targets_sha256==sha);
                    match k::del_binding(automated,seq_ok,hash_ok).unwrap(){
                        1=>return Err(TrustError::TimestampBindingMismatch{detail:"timestamp targets_sequence disagrees with targets.sequence"}),
                        2=>return Err(TrustError::TimestampBindingMismatch{detail:"timestamp targets_sha256 disagrees with targets envelope digest"}),
                        _=>{}
                    }
                    let floor=snapshot.targets_seq_floor;
                    let pin=snapshot.targets_sha256;
                    match k::del_trust_pin(false,false,true,pin==[0;32],pin==sha,seq,floor).unwrap(){
                        1=>return Err(TrustError::TargetsRollback{seq,floor}),
                        2=>return Err(TrustError::ImmutableConflict{seq}),
                        _=>{}
                    }
                    snapshot.targets_sha256=sha;
                },
                15=>snapshot.targets_seq_floor=target.as_ref().unwrap().1.sequence,
                _=>unreachable!(),
            }
            Ok(())
        })().err();
    }
}
