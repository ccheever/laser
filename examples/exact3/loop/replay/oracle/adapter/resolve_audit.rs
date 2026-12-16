    let edited=|locations:Locations|changed.iter().any(|p|locations.0.contains(&p.as_str()));
    let pair=|locations:Locations|locations.0.map(|p|inputs.get(p).filter(|x|x.link.is_none()));
    let [old,new]=pair(RECORD_PATHS);
    let [a,b]=pair(REPLAY_PATHS);
    let flags=[inputs.contains_key(AUDIT_SOURCE),old.is_some(),new.is_some(),a.is_some(),b.is_some(),
        edited(RECORD_PATHS),edited(REPLAY_PATHS),changed.iter().any(|p|changes_replay_input(p))]
        .map(u8::from);
    let mut answer=[0;4];
    assert!(super::abi::lo_replay_audit(&flags,&mut answer).unwrap());
    let mut refusals=Vec::new();
    let [record,ceilings]=[RECORD_PATHS,REPLAY_PATHS].map(|locations|{
        let [a,b]=locations.0;
        let index=if a==FILE{0}else{1};
        let values=pair(locations);
        match answer[index]{
            0=>None,
            1=>Some((a,values[0].unwrap())),
            2=>Some((b,values[1].unwrap())),
            code=>{
                let problem=match code{3=>"neither exists",4=>"both exist",_=>unreachable!()};
                let reason=format!("keep exactly one of {a} and {b}; {problem}");
                refusals.push(Refusal{file:a,reason,append:None});
                None
            }
        }
    });
    if answer[2]==0 {return Ok(refusals);}
