        let count=u32::try_from(args.len()).unwrap();
        let mut row=vec![0;2+args.len()*2];
        let mut ordinal=u32::MAX;
        let mut code=Code::default();
        loop {
            let next=cl_ffi::cl_handlers_step(count,self.actions[ai].0,ordinal,code.offset,code.len,&mut row).unwrap();
            if next==u32::MAX {break}
            ordinal=next;
            code=self.expr_code(&args[next as usize],scope,locals)?;
        }
        let kind=EventKind::from_name(event).expect("tag table admitted an unknown handler");
        let codes=row[2..].chunks_exact(2).map(|p|Code{offset:p[0],len:p[1]}).collect();
        handlers.push((kind,ActionsId(row[1]),codes));
        Ok(())
    }
}
