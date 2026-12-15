    pub fn take_clipboard_writes(&mut self,mut write:impl FnMut(&str)){
        if let Some(session)=self.session.as_mut(){
            let plan=&self.plan;
            for (name,args) in session.drain_matching_commands(|n|exact_core_plan::clipboard_command(plan,n)){
                let fields=match args.first(){Some(exact_plan::Value::Record(f))=>Some(f),_=>None};
                let index=ce_bindings::ce_take_clipboard_writes(plan.module_named(&name).is_some(),args.len().try_into().unwrap(),fields.is_some(),fields.map_or(0,|f|f.len().try_into().unwrap())).unwrap();
                let text=match index{1=>args[0].as_str(),2=>fields.unwrap()[0].as_str(),_=>None};
                if let Some(text)=text{write(text)}
            }
        }
    }
    pub fn take_haptics(&mut self,mut emit:impl FnMut(u8)){
        if let Some(session)=self.session.as_mut(){
            for args in session.drain_named_commands("haptic"){
                if let [v]=args.as_slice(){
                    if let Some(s)=v.as_str(){
                        let code=ce_bindings::ce_take_haptics(s.as_bytes()).unwrap();
                        if code!=255{emit(code as u8)}
                    }
                }
            }
        }
    }
    pub fn take_surface_messages(&mut self)->Vec<crate::SurfaceMessage>{
        let q=&mut self.window.surface_messages;
        let n=q.len();
        let mut ids=vec![0;n];
        assert_eq!(ce_bindings::ce_take_surface_messages(&mut q.order,n.try_into().unwrap(),&mut ids).unwrap(),0);
        let result=ids.into_iter().map(|id|q.pool[(id-1) as usize].take().unwrap()).collect();
        *q=Default::default();
        result
    }
    pub fn pop_surface_message(&mut self)->Option<crate::SurfaceMessage>{
        let q=&mut self.window.surface_messages;
        let n=q.len();
        let id=ce_bindings::ce_pop_surface_message(&mut q.order,n.try_into().unwrap()).unwrap();
        if id==0{return None}
        q.order.pop();
        q.free.push(id);
        let result=q.pool[(id-1) as usize].take();
        if q.order.is_empty(){*q=Default::default();}
        result
    }
