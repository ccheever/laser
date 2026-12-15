        let mut value=None;
        let mut fault=None;
        let mut bytes=None;
        let mut fresh=None;
        let mut next=crate::k::term_ibex_next(std::slice::from_mut(&mut self.faults),0,true,false).unwrap();
        loop {
            let (ok,retired)=match next {
                1=>match self.engine.call_stateless(&self.module,export,args,signature) {
                    Ok(reply)=>{bytes=Some(reply.value_bytes);(true,false)}
                    Err(err)=>{fault=Some(err);(false,self.engine.is_retired())}
                },
                2=>{
                    let mut reader=exact_plan::bytes::Reader::new(bytes.as_ref().unwrap());
                    match Value::decode(&mut reader){
                        Ok(v)=>{value=Some(v);(true,false)}
                        Err(e)=>{
                            fault=Some(RuntimeFault::RuntimeError{detail:ibex_message(false,&format!("{e:?}"))});
                            (false,false)
                        }
                    }
                }
                3=>{fresh=IbexEngine::new(self.config.clone()).ok();(fresh.is_some(),false)}
                4=>return Ok(value.unwrap()),
                5=>return Err(fault.unwrap()),
                6=>{self.engine=fresh.unwrap();return Err(fault.unwrap())}
                _=>unreachable!()
            };
            next=crate::k::term_ibex_next(std::slice::from_mut(&mut self.faults),next,ok,retired).unwrap();
        }
