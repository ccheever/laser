        let kind=match target {
            None=>0,
            Some(StateTarget::NativeFocusOutline)=>1,
            Some(StateTarget::NativeControl)=>2,
            Some(StateTarget::NativeButton)=>3,
            Some(StateTarget::ListRow)=>4,
        };
        let mut plan=vec![0;2+expanded.len()*3];
        let mut message=[0;256];
        let action=cl_ffi::cl_styles_state_route(
            &crate::lower_select_k::names(expanded),kind,u32::try_from(class_len).unwrap(),
            &mut plan,&mut message,
        ).unwrap();
        crate::tags::record("state_route");
        if action==0 {return Ok(None)}
        let error=|| {
            let (id,detail)=std::str::from_utf8(&message[..action as u32 as usize]).unwrap().split_once('\0').unwrap();
            let id=match id {
                "lower-state-target"=>"lower-state-target",
                "lower-state-press-paint"=>"lower-state-press-paint",
                _=>panic!("invalid state diagnostic"),
            };
            LowerError {id,message:detail.to_owned(),span:expanded[plan[1] as usize].span}
        };
        match action>>32 {
            2=>return Err(error()),
            1|3=>(),
            _=>panic!("invalid state part input"),
        }
        let first=&expanded[plan[0] as usize-1];
        let mut parts:Vec<(&str,Attr,bool)>=vec![];
        let mut base=vec![];
        for (attr,step) in expanded.iter().zip(plan[2..].chunks_exact(3)) {
            if step[0]==u32::MAX {
                base.push(attr.clone());
                continue;
            }
            let at=step[0] as usize;
            let state=&attr.name[1..at];
            let row=Attr{name:attr.name[at+1..].to_string(),..attr.clone()};
            if step[2]!=0 {
                let fns=&self.fns;
                shorthands::computed_list(&row.name,&row.value,&|f| fns.get(f).map(|(_,b)|*b))?;
            }
            if let Some(e)=refusal(state,&row,true){return Err(e)}
            parts.push((state,row,step[1]!=0));
        }
        if action>>32==3 {return Err(error())}
