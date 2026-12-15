        if dk::ce_core_drawing_take_canvas_revision(&self.clock,false).unwrap()==0 {return Ok(None)}
        self.refresh()?;
        #[cfg(exact_canvas_images)]
        let mounting=self.waiting_on_canvas_mount();
        #[cfg(not(exact_canvas_images))]
        let mounting=false;
        let core=match dk::ce_core_drawing_take_canvas_revision(&self.clock,mounting).unwrap() {
            0=>return Ok(None),
            1=>self.core.take_revision()?,
            2=>self.core.take_whole_revision()?,
            _=>return Err("canvas revisions exhausted; reopen the session".into()),
        };
        let mut ack=None;
        let mut scene=match dk::ce_drawing_source(&self.clock,core.is_some(),self.draws.ready()).unwrap() {
            0=>return Ok(None),
            1=>{
                let scene=core.unwrap();
                let h=scene.header;
                self.scene=Some(SceneHead{header:h,roots:scene.children[..h.roots as usize].to_vec()});
                ack=Some(Acknowledgement::new(h.session,h.revision,h.generation));
                scene
            },
            2=>{
                let head=self.scene.as_ref().unwrap();
                Revision{header:exact_scene::Header{whole:0,tables:0,..head.header},
                    children:head.roots.clone(),..Revision::default()}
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
        assert!(dk::ce_drawing_publish_clock(&mut self.clock,ack.is_some(),h.revision,
            h.generation,cfg!(exact_native),h.whole!=0,h.base,&mut header).unwrap());
        self.scene_ack=ack;
        scene.header.revision=header[0];
        scene.header.generation=header[1] as u32;
        scene.header.base=header[2];
        let drawings=self.draws.publish(self.core.view.scene.session(),self.incarnation.stamp(),self.scale,header[0]);
