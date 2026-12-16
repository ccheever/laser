        let mut clock=self.clock();
        if dk::ce_core_drawing_take_canvas_revision(&clock,false).unwrap()==0 {return Ok(None)}
        self.refresh()?;
        #[cfg(exact_canvas_images)]
        let mounting=self.waiting_on_canvas_mount();
        #[cfg(not(exact_canvas_images))]
        let mounting=false;
        let core=match dk::ce_core_drawing_take_canvas_revision(&clock,mounting).unwrap() {
            0=>return Ok(None),
            1=>self.core.take_revision()?,
            2=>self.core.take_whole_revision()?,
            _=>return Err("canvas revisions exhausted; reopen the session".into()),
        };
        let inner=core.is_some();
        let mut scene=match dk::ce_drawing_source(&clock,core.is_some(),self.draws.ready()).unwrap() {
            0=>return Ok(None),
            1=>core.unwrap(),
            2=>{
                let mut h=[0;8];
                let mut children=vec![0;self.head.get_mut().count(0).unwrap() as usize];
                assert!(self.head.get_mut().restore(0,&mut h,&mut children).unwrap());
                Revision{header:exact_scene::Header::new(h[0],h[1],h[2],h[3],
                    h[4] as u32,h[5] as u32,h[6] as u32,h[7] as u32),
                    children,..Revision::default()}
            },
            3=>{
                let tables=self.core.project_tables()?.ok_or("open the app before republishing")?;
                let Some(scene)=exact_scene::Producer::new(self.core.view.scene.session(),1)?.next(tables)? else {
                    return Ok(None)
                };
                scene
            },
            _=>return Err("publish the canvas nodes before their lists".into()),
        };
        let h=scene.header;
        let mut header=[0;3];
        assert!(dk::ce_drawing_publish_clock(&mut clock,inner,h.revision,
            h.generation,cfg!(exact_native),h.whole!=0,h.base,&mut header).unwrap());
        if inner {
            assert!(self.head.get_mut().remember(0,h.session,h.revision,h.base,header[0],
                    h.schema,h.generation,h.roots,&scene.children).unwrap());
        }
        self.keep_clock(&clock);
        scene.header.revision=header[0];
        scene.header.generation=header[1] as u32;
        scene.header.base=header[2];
        let drawings=self.draws.publish(self.core.view.scene.session(),self.incarnation.stamp(),self.scale,header[0]);
