    #[cfg(test)]
    pub(crate) fn set_viewport(&mut self,w:f64,h:f64)->Result<(),BakeRunError>{
        self.advance(0,w,h)
    }
    pub(crate) fn set_time(&mut self,epoch:f64,offset:f64)->Result<(),BakeRunError>{
        self.advance(1,epoch,offset)
    }
    pub(crate) fn set_root_font_size(&mut self,size:f64)->Result<(),BakeRunError>{
        self.advance(2,size,0.)
    }
    fn advance(&mut self,setting:u32,a:f64,b:f64)->Result<(),BakeRunError>{
        let (x,y)=(a.to_bits(),b.to_bits());
        self.eval.change([setting,x as u32,(x>>32) as u32,y as u32,(y>>32) as u32]);
        let locale=resolved_locale(&self.plan,&self.eval.slots);
        loop {
            let state=self.eval.state.borrow();
            match word(&state,0) {
                2=>return Err(BakeRunError::Eval(if setting==1{"non-finite time"}else{"invalid root font size"}.into())),
                0=>{drop(state);self.eval.payloads.borrow_mut().clear();return self.project();}
                4=>{},
                _=>unreachable!()
            }
            let index=word(&state,4);
            let i=index as usize;
            let source=self.plan.str(self.plan.resources[i].source);
            let args=self.resource_args[i].as_deref().unwrap_or(&[]);
            let mut viewport=self.viewport;
            viewport.width=f64::from_bits(wide(&state,8));
            viewport.height=f64::from_bits(wide(&state,16));
            let result=host_fact_answer(&self.plan,i,source,args,viewport,
                f64::from_bits(wide(&state,24)),f64::from_bits(wide(&state,32)),
                f32::from_bits(word(&state,40)),&locale,"");
            drop(state);
            match result {
                Ok(value)=>{
                    let id=self.eval.handle(i,value);
                    self.eval.change([3,index,id,1,0]);
                }
                Err(error)=>{
                    self.eval.change([3,index,!0,0,0]);
                    return Err(error);
                }
            }
        }
    }
