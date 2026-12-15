    pub fn new(base:usize)->Self{
        let mut state=[0;3];
        assert!(ab_bridge::ab_open_budget(base as u64,&mut state).unwrap());
        Self{used:state[0]as usize,limit:state[1]as usize,#[cfg(debug_assertions)]allocated:state[2]as usize}
    }
    pub fn preflight(&mut self, json:&Json, bin:&[u8], nodes:usize) -> Result<(), Fault> {
        let Json(t,text)=json;
        let mut state=[self.used as u64,self.limit as u64,0,0,0,0,0];
        let code=ab_bridge::ab_preflight(t,text,bin,nodes as u64,&mut state).unwrap();
        self.used=state[0] as usize;
        if code==0 {return Ok(());}
        let reason=crate::gltf_document::MESSAGES[code as usize];
        if state[6]==0 {return Err(model_fault(reason));}
        let mut location=[0;96];
        let n=ab_bridge::ab_budget_location(&state,&mut location).unwrap();
        let tag=["A-model","A-model-animation-limit","A-model-clip-name","A-model-sampler","A-model-keys","A-model-marker"][state[6] as usize];
        Err(no(tag,std::str::from_utf8(&location[..n as usize]).unwrap(),reason))
    }
}
