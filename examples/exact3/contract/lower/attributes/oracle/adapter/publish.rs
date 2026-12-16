        let count=u32::try_from(args.len()).unwrap();
        let mut row=vec![0;2+args.len()*2];
        let mut ordinal=u32::MAX;
        let mut code=Code::default();
        loop {
            let next=cl_ffi::cl_handlers_step(count,self.actions[ai].0,ordinal,code.offset,code.len,&mut row).unwrap();
            if next==u32::MAX {break}
            ordinal=next;
            code=self.attribute_argument(&args[next as usize],scope,locals)?;
        }
        let wire=event_wire(event).expect("tag table admitted an unknown handler");
        let result=cl_ffi::cl_handlers_event(wire,&self.b.plan().code,&mut row).unwrap();
        let kind=EventKind::from_wire(u8::try_from(result.checked_sub(1).unwrap()).unwrap()).unwrap();
        let codes=row[2..].chunks_exact(2).map(|p|Code{offset:p[0],len:p[1]}).collect();
        handlers.push((kind,ActionsId(row[1]),codes));
        Ok(())
    }
}

pub(crate) fn argument_name(i:usize)->String{
    let mut dst=[0;13];
    let n=cl_ffi::cl_handlers_param_name(i.try_into().unwrap(),&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

pub(crate) fn event_wire(event:&str)->Option<u8>{
    let id=cl_ffi::cl_handlers_kind(crate::tables::tag_loan(event).as_bytes()).unwrap();
    u8::try_from(id).ok()
}
