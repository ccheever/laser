from pathlib import Path


def turn(text,forward):
    return forward(text,{
        "job_step":Path(__file__).with_name("job_turn.rs").read_text(),
        "claim":"""if k::sw_turn_call(0,0,false,self.stopped.is_some(),false,false,self.log.end).unwrap()==0{
                return Err(self.stopped.clone().unwrap())
            }
            let result=self.check_writer();
            if k::sw_turn_call(0,0,true,false,result.is_err(),false,self.log.end).unwrap()==6{
                self.stopped=result.as_ref().err().cloned();
            }
            result""",
        "maintenance_step":"""let request=if force{2}else{1};
            let op=k::sw_turn_call(request,0,false,self.stopped.is_some(),false,false,self.log.end).unwrap();
            if op==0{return Err(self.stopped.clone().unwrap())}
            #[cfg(feature="observe")]
            let _span=meter::span(if op==3{Cause::InlineSlice}else{Cause::Slice},0);
            let result=self.step(op==3);
            #[cfg(test)]
            let again=self.defect==Defect::RefusedSliceGoesOn;
            #[cfg(not(test))]
            let again=false;
            if k::sw_turn_call(request,0,true,false,result.is_err(),again,self.log.end).unwrap()==6{
                self.stopped=result.as_ref().err().cloned();
            }
            result""",
        "maintain_flushing_log":"""match k::sw_turn_call(3,0,false,self.stopped.is_some(),false,false,self.log.end).unwrap(){
                0=>return Err(self.stopped.clone().unwrap()),
                5=>return exact_store_api::Store::maintain(self),
                4=>(),
                _=>unreachable!()
            }
            #[cfg(feature="observe")]
            let _span=meter::span(Cause::Slice,0);
            let result=self.step(true);
            let code=result.as_ref().map_or(0,|s|*s as u32);
            match k::sw_turn_call(3,code,true,false,result.is_err(),false,self.log.end).unwrap(){
                6=>{self.stopped=result.err();Err(self.stopped.clone().unwrap())}
                8=>Err(Refusal::Full),
                9=>Ok(true),
                10=>Ok(false),
                _=>unreachable!()
            }""",
    })
