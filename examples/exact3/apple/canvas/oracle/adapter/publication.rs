        // Lend the typed provider fields in drawing order. K computes all
        // command, metadata and error ranges before they become C views.
        let mut rows=Vec::with_capacity(frame.drawings.len());
        let mut input=Vec::with_capacity(frame.drawings.len());
        let mut lengths=Vec::new();
        let mut slab=Vec::new();
        let mut message_cap=0;
        let mut command_cap=0;
        for drawing in frame.drawings {
            let node=drawing.identity.node;
            let b=drawing.content;
            rows.push(k::AppleRowInfo{node,generation:drawing.identity.generation,
                x:b.x.to_bits(),y:b.y.to_bits(),width:b.width.to_bits(),height:b.height.to_bits(),
                scale:drawing.scale.to_bits(),reset:u32::from(drawing.reset)});
            let (failure,reason)=match engine.draw_failure(node) {
                Some(DrawFailure::Drawer(s) | DrawFailure::Unavailable(s))=>(1,s.as_str()),
                Some(DrawFailure::UnknownSurface(_))=>(2,""),
                Some(DrawFailure::Full)=>(3,""),
                None=>(0,""),
            };
            let surface=engine.draw_surface(node);
            let name=surface.unwrap_or("");
            slab.extend_from_slice(name.as_bytes());
            slab.extend_from_slice(reason.as_bytes());
            message_cap+=name.len()+reason.len()+264;
            input.push(k::AppleCanvasLoan{surface:surface.map_or(u32::MAX,|s|s.len() as u32),
                failure,reason:reason.len() as u32,lists:drawing.list.lists.len() as u32});
            for bytes in &drawing.list.lists {
                lengths.push(bytes.len() as u32);
                slab.extend_from_slice(bytes);
                command_cap+=bytes.len()/8;
            }
        }
        let mut views=vec![k::AppleCanvasView::default();rows.len()];
        let mut commands=vec![Command::default();command_cap];
        let mut messages=vec![0;message_cap];
        let n=k::apple_canvas_publish(&rows,&input,&lengths,&slab,&mut views,&mut commands,&mut messages)
            .map_err(|_|"Canvas frame loan exceeds capacity")?;
        if n<0 {return Err("Canvas frame loan refused".into());}
        commands.truncate(n as usize);
        let mut loan=canvas_worker::host::Session::new(1).map_err(|_|"frame owner allocation")?;
        loan.create(0).map_err(|_|"frame owner creation")?;
        let scene=Box::new(frame.scene);
        let h=scene.header;
        let handle=std::ptr::from_ref(scene.as_ref()) as u64;
        if !loan.lend(0,h.session,h.revision,h.generation as u64,handle,h.whole!=0,drawing_only).unwrap() {
            return Err("invalid Canvas revision".into());
        }
        for (meta,view) in rows.iter().zip(&views) {
            let words=[meta.node as u64,meta.generation as u64,meta.x as u64,meta.y as u64,
                meta.width as u64,meta.height as u64,meta.scale,meta.reset as u64,view.first as u64,
                view.count as u64,view.start as u64,view.len as u64];
            if !loan.store(0,&words,n as u32,messages.len() as u32).unwrap() {
                return Err("invalid Canvas row".into());
            }
            if view.len!=0 {
                let text=&messages[view.start as usize..][..view.len as usize];
                eprintln!("{}",std::str::from_utf8(text).unwrap());
            }
        }
        #[cfg(exact_canvas_measure)]
        assert!(self.state.get_mut().charge(0,3,n as u64).unwrap());
