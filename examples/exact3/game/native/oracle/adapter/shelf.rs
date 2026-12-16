    let (mut state,mut step,mut ok)=([0;3],0,true);
    let (mut facts,mut catalogue,mut wanted,mut bytes)=(vec![],vec![],vec![],vec![]);
    let mut refused=String::new();
    loop {
        step=gn::gn_shelf(step,ok,cfg!(debug_assertions),seed==Some(Seed::DecodesItself),&mut state).unwrap();
        let result:Result<(),String>=match step{
            1=>read("facts").map(|v|facts=v),
            2=>{
                let game=data::encode(start.args());
                let mut args=vec![0;gn::gn_shelf_origin(Facts::ID,&facts,&game,&mut []).unwrap() as usize];
                gn::gn_shelf_origin(Facts::ID,&facts,&game,&mut args).unwrap();
                let (identity,at,producers)=start.parts();
                let producers=producers.clone();
                session.make(||Ok(Origin::supplied::<G>(identity,args,at,|_|{}).drawn_by(producers))).map(|_|()).map_err(Into::into)
            }
            3=>read("catalogue").map(|v|catalogue=v),
            4=>session.shelve(std::mem::take(&mut catalogue),add,[exact_game_2d::arrive,decodes_itself][state[2]as usize]).map(|_|()).map_err(Into::into),
            5=>session.wanted().map(|v|{
                wanted=v.into_iter().collect::<Vec<u64>>();
                state[0]=wanted.len().try_into().unwrap();
            }).map_err(|e:Refusal|e.into()),
            6=>{
                let mut name=[0;24];
                assert!(gn::gn_record_path(wanted[state[1]as usize],&mut name).unwrap());
                read(std::str::from_utf8(&name).unwrap()).map(|v|bytes=v)
            }
            7=>session.record(wanted[state[1]as usize],std::mem::take(&mut bytes)).map(|_|()).map_err(|e:Refusal|e.into()),
            8=>Err(session.absent().into()),
            9=>return Err(named(baked,refused)),
            12=>return Ok(()),
            13|14=>return Err(refused),
            _=>unreachable!()
        };
        ok=result.is_ok();
        if let Err(e)=result {refused=e}
    }
}

fn named(baked:&Path, refused:String)->String{
    let paths=std::fs::read_to_string(baked.join("catalogue.paths")).unwrap_or_default();
    let render=|dst:&mut[u8]|gn::gn_asset_error(paths.as_bytes(),refused.as_bytes(),dst).unwrap() as usize;
    let mut bytes=vec![0;render(&mut [])];
    render(&mut bytes);
    String::from_utf8(bytes).unwrap()
}
