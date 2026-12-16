        // Lend the typed provider fields in drawing order. K computes all
        // command, metadata and error ranges before they become C views.
        let size=|n:usize|u32::try_from(n).map_err(|_|"Canvas frame exceeds slice capacity");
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
            input.push(k::AppleCanvasLoan{surface:if surface.is_some(){size(name.len())?}else{u32::MAX},
                failure,reason:size(reason.len())?,lists:size(drawing.list.lists.len())?});
            for bytes in &drawing.list.lists {
                let bytes=&bytes[..bytes.len().min(exact_canvas::list::SEAL_BYTES+1)];
                lengths.push(size(bytes.len())?);
                slab.extend_from_slice(bytes);
                command_cap+=bytes.len()/8;
            }
        }
        let mut views=vec![k::AppleCanvasView::default();rows.len()];
        let mut commands=vec![Command::default();command_cap];
        let mut messages=vec![0;message_cap.min(u32::MAX as usize)];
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
            for chunk in commands[view.first as usize..][..view.count as usize].chunks(256) {
                let packed=chunk.iter().flat_map(|c|[c.op as u64,c.a,c.b,c.c,c.d,c.e,c.f]).collect::<Vec<_>>();
                if !loan.append(0,&packed).unwrap(){return Err("invalid command run".into())}
            }
            let text=&messages[view.start as usize..][..view.len as usize];
            for part in text.chunks(65536) {
                if !loan.stage_text(0,part).unwrap() {return Err("invalid diagnostic run".into())}
            }
            if !loan.store(0,&words).unwrap() {
                return Err("invalid Canvas row".into());
            }
        }
        // The C ABI needs stable contiguous pointers until frame release.
        // Project the committed owner arenas once, before exposing them.
        let end=views.last().map_or(0,|v|v.start as usize+v.len as usize);
        messages.truncate(end);
        for (i,part) in messages.chunks_mut(65536).enumerate() {
            assert!(loan.text(0,size(i*65536)?,part).unwrap());
        }
        for view in &views {
            if view.len!=0 {
                let text=&messages[view.start as usize..][..view.len as usize];
                eprintln!("{}",std::str::from_utf8(text).unwrap());
            }
        }
        let mut packed=[0;256*7];
        for (i,chunk) in commands.chunks_mut(256).enumerate() {
            let words=&mut packed[..chunk.len()*7];
            assert!(loan.project(0,size(i*256)?,words).unwrap());
            for (dst,w) in chunk.iter_mut().zip(words.chunks_exact(7)) {
                *dst=Command{op:w[0] as u32,a:w[1],b:w[2],c:w[3],d:w[4],e:w[5],f:w[6]};
            }
        }
        #[cfg(exact_canvas_measure)]
        self.charge(3,n as usize);
