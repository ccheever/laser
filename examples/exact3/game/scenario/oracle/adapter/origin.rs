        let source=exact_game_core::Content::default();
        let (tag,bytes,seed,identity,content)=match scenario.start.as_ref().map(|s|&s.origin) {
            Some(Origin::New{arguments,seed,identity})=>(0,arguments.as_slice(),*seed,Some(*identity),&[][..]),
            Some(Origin::Save(bytes))=>(1,bytes.as_slice(),0,None,&[][..]),
            Some(Origin::Capsule{bytes,tick,identity})=>(2,bytes.as_slice(),*tick,Some(*identity),&[][..]),
            Some(Origin::SaveWith{bytes,content})=>(3,bytes.as_slice(),0,None,content.as_slice()),
            None=>(4,&[][..],0,None,&[][..])
        };
        let mut state=[0;2];
        let mut args=None::<G::Args>;
        let mut capsule=None::<Capsule>;
        let mut replay=None::<Replay>;
        let mut world=None::<Sim>;
        let mut failure=None::<String>;
        loop {
            let req=scenario_k::sc_origin(&mut state,tag,content.len().try_into().unwrap(),failure.is_none()).unwrap();
            match req {
                0=>break,
                10=>return Err(failure.unwrap()),
                11=>return Err(crate::drive::sc_drive_message(1,0,"","")),
                _=>{}
            }
            failure=(||->Result<(),String>{
                match req {
                    1=>args=Some(data::decode::<G::Args>(bytes).map_err(|e|format!("start arguments were refused: {e}"))?),
                    2=>world=Some(Sim::new::<G>(args.take().unwrap(),seed,identity.unwrap()).map_err(|e|e.to_string())?),
                    3=>world=Some(Sim::load::<G>(bytes).map_err(|e|e.to_string())?),
                    4=>capsule=Some(Capsule::decode(bytes).map_err(|e|e.to_string())?),
                    5=>replay=Some(Replay::open::<G>(capsule.as_ref().unwrap(),identity.unwrap()).map_err(|e|e.to_string())?),
                    6=>{replay.as_mut().unwrap().seek(Tick(seed)).map_err(|e|e.to_string())?;}
                    7=>world=Some(Sim::load::<G>(&replay.as_ref().unwrap().sim().save()).map_err(|e|e.to_string())?),
                    8=>{source.add(content[state[1] as usize].clone());}
                    9=>world=Some(Sim::load_with::<G>(bytes,&source).map_err(|e|e.to_string())?),
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
        let start=scenario.start.as_ref().unwrap();
        let mut sim=world.unwrap();
