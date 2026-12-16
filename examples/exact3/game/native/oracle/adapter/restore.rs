        let mut session=sized(seed);
        let mut step=0;
        loop{
            step=gn::gn_start_session(step,self.shaders.is_some(),self.pictures.is_some()).unwrap();
            match step{
                1=>{session.record_shader_selections()?;}
                2=>{
                    let (baked,add)=self.pictures.as_ref().unwrap();
                    crate::shelf::make::<G>(&mut session,self,baked,*add,seed)?;
                }
                3=>{
                    session.make(||Ok(Origin::native::<G>(self.identity,self.args.clone(),self.seed,self.producers.clone())))?;
                }
                4=>return Ok(session),
                _=>unreachable!()
            }
        }
    }

    pub(crate) fn restore(&self,session:&mut Session,defaults:Option<exact_game_session::Bindings>)->Result<Restored,String>{
        let (mut step,mut reply)=(0,0);
        let (mut store,mut blob,mut settings,mut bindings)=(None,Vec::new(),None,None);
        let mut ends=[0;3];
        let mut error=String::new();
        loop{
            step=gn::gn_restore(step,reply,self.store.is_some(),ends[0]==ends[1]).unwrap();
            let result:Result<(),String>=match step{
                1=>DirectoryStore::open(self.store.as_ref().unwrap()).map(|s|store=Some(s)).map_err(|e|e.to_string()),
                2=>match store.as_ref().unwrap().get(SAVE){
                    Ok(None)=>{reply=2;continue}
                    Ok(Some(b))=>{blob=b;Ok(())}
                    Err(e)=>Err(e.to_string()),
                }
                3=>held::kept_offsets(&blob).map(|v|ends=v),
                4=>exact_game_session::PlayerSettings::decode(&blob[ends[1]..ends[2]]).map(|s|{
                    bindings=s.bindings().cloned();
                    settings=Some(s)
                }).map_err(String::from),
                5=>session.load(&blob[ends[0]..ends[1]]).map(|_|()).map_err(String::from),
                6=>session.restore_settings(settings.take().unwrap()).map(|_|()).map_err(String::from),
                7=>store.as_mut().unwrap().drop(SAVE).map_err(|e|e.to_string()),
                8=>self.session(None).map(|s|*session=s),
                9=>return Ok(Restored{store,bindings:defaults,refusal:None}),
                10=>return Ok(Restored{store,bindings,refusal:None}),
                11=>{
                    let render=|dst:&mut[u8]|gn::gn_stored_error(error.as_bytes(),dst).unwrap() as usize;
                    let mut bytes=vec![0;render(&mut [])];
                    render(&mut bytes);
                    let reason=String::from_utf8(bytes).unwrap();
                    return Ok(Restored{store,bindings:defaults,refusal:Some(reason)})
                }
                12=>return Err(error),
                _=>unreachable!()
            };
            reply=match result{Ok(())=>0,Err(e)=>{error=e;1}}
        }
    }
