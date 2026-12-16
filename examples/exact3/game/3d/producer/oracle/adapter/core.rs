    fn flags(&self)->u64{if cfg!(debug_assertions){self.faults}else{0}}
    pub(crate) fn fault(&self,fault:SolidsFault)->bool{
        k::g3_solids_fault(self.faults,fault as u32,cfg!(debug_assertions)).unwrap()
    }
    fn pipeline(&self,mut p:Pipeline,op:u32)->Pipeline{
        if op&1!=0{p=p.fragment("lit_cutout_depth");}
        if op&2!=0{p=(self.local_shadows.as_ref().unwrap().1.read)(p,self.shadows.map_or(0,|(s,_)|s.cascades));}
        if op&4!=0{p=p.lazy();}
        if op&8!=0{p=p.cull_back();}
        p
    }
    pub(crate) fn colour(&self,kind:usize,entry:&'static str)->Pipeline{
        let op=k::g3_solids_pipeline(kind as u32,false,entry.as_bytes(),self.local_shadows.is_some(),self.flags()).unwrap();
        self.pipeline(Pipeline::new(Role::Color,"lit_vertex",&LAYOUT).fragment(entry).linear(),op)
    }
    pub(crate) fn depth(&self,kind:usize)->Pipeline{
        let op=k::g3_solids_pipeline(kind as u32,true,&[],false,self.flags()).unwrap();
        self.pipeline(Pipeline::new(Role::DepthOnly,"lit_vertex",&LAYOUT),op)
    }
    fn high(&self)->bool{self.shadows.is_some_and(|(s,_)|s.quality==crate::ShadowQuality::High)}
    #[cfg(not(exact_baked_shaders))]
    fn text(&self)->String{
        let mut text=WGSL.to_owned();
        let features=[self.shadows.is_some(),self.panes.is_some(),self.models.is_some(),self.lamps.is_some(),
            self.local_shadows.is_some(),self.glows.is_some(),self.effects.is_some(),self.cloud_shadow.is_some(),
            self.ibl.is_some(),self.bounce.is_some()];
        let mask=features.into_iter().enumerate().fold(0,|m,(i,on)|m|((on as u32)<<i));
        let mut ops=[0;14];
        let n=k::g3_solids_text(mask,self.mip_grad_scale.to_bits(),cfg!(all(exact_3d_seed_host,target_arch="wasm32")),cfg!(debug_assertions),self.high(),&mut ops).unwrap();
        for &op in &ops[..n as usize]{
            match op{
                0=>{let (s,p)=self.shadows.unwrap();(p.text)(&mut text,&s);}
                1=>(self.panes.unwrap().text)(&mut text,self.shadows.is_some()),
                2=>{let (m,h)=self.models.as_ref().unwrap();(h.text)(m,&mut text);}
                3=>{let (l,h)=self.lamps.as_ref().unwrap();(h.text)(l,&mut text);}
                4=>{let (a,h)=self.local_shadows.as_ref().unwrap();(h.text)(a,self.shadows.map_or(0,|(s,_)|s.cascades),&mut text);}
                5=>self.glows.as_ref().unwrap().text(&mut text),
                6=>{let (e,h)=self.effects.as_ref().unwrap();(h.text)(e,self.models.is_some(),&mut text);}
                7=>{let (c,h)=self.cloud_shadow.as_ref().unwrap();(h.text)(c,&mut text);}
                8=>{let (i,h)=self.ibl.as_ref().unwrap();(h.text)(i,&mut text);}
                9=>self.bounce.as_ref().unwrap().text(&mut text),
                10=>models::patch_mip_bias(&mut text),
                11=>{
                    let mut dst=vec![0;text.len()+1];
                    let mut work=vec![0;dst.len()];
                    let q=k::g3_solids_fault_text(0,text.as_bytes(),true,&mut dst,&mut work).unwrap();
                    assert_eq!(q.status,0);dst.truncate(q.detail as usize);text=String::from_utf8(dst).unwrap();
                }
                #[cfg(debug_assertions)]
                12=>faults::apply_shader_faults(self.faults,&mut text),
                #[cfg(debug_assertions)]
                13=>text=crate::shadow_quality::apply_high_shadow_fault(text,self.shadow_quality_fault),
                _=>unreachable!()
            }
        }
        text
    }
    fn drawn(&self,posed:&Posed<'_>)->Pose{
        let (before,now)=posed.pair();
        phase_pose(posed.pose,before,now,self.flags())
    }
    pub(crate) fn lights(&self)->[u8;PAYLOAD]{
        let sun=self.sun.as_ref().map(|(_,s)|crate::bridge::sun(s));
        let fill=self.fill.as_ref().map(|(_,s)|crate::bridge::fill(s));
        let env=self.environment.as_ref().map(|(_,s)|crate::bridge::environment(s));
        let mask=sun.is_some() as u32|((fill.is_some() as u32)<<1)|((env.is_some() as u32)<<2)|((self.high() as u32)<<3);
        let radius=self.shadows.map_or(0,|(s,_)|s.filter_radius.to_bits());
        let mut bytes=[0;PAYLOAD];
        assert!(k::g3_solids_lights(mask,self.mip_grad_scale.to_bits(),radius,
            &sun.unwrap_or_else(||k::g3_sun_new(0,0,0,0).unwrap()),
            &fill.unwrap_or_else(||k::g3_fill_new(0,0,0,0).unwrap()),
            &env.unwrap_or_else(||k::g3_environment_day().unwrap()),&mut bytes).unwrap());
        bytes
    }
    pub(crate) fn batches(&self,(role,pass):(Role,&mut Pass<'_>),[sun,lit]:[usize;2],key:u64,pairs:impl Iterator<Item=(u64,usize)>)->u64{
        let drawn=self.drawn.as_ref().expect("a registered producer");
        let at=drawn.at.map(|a|a.map(|x|x as u32));
        let mut delta=k::g3_model_work_new().unwrap();
        for (cls,shape) in pairs{
            let h=&self.shapes[shape].1;
            let q=k::g3_solids_batch(key,self.flags(),cls as u32,shape as u32,sun as u32,lit as u32,
                role==Role::Color,pass.name()==crate::local_shadows::ATLAS_NAME,at.as_flattened(),
                &[h.first_index,h.reversed,h.count,h.base_vertex as u32]).unwrap();
            if q.op==0{continue}
            pass.draw(Batch::new(drawn.pipelines[q.target as usize],drawn.solids)
                .range(q.first,q.count).base_vertex(q.generation as i32).keys(q.serial..q.offset));
            assert!(k::g3_model_work_note(&mut delta,0,1).unwrap());
        }
        delta.batches
    }
    pub(crate) fn place(&self,view:&ViewMath,posed:&Posed<'_>)->Option<Placed>{
        let mut tint=[0;4];
        let shape=k::g3_solids_tint(posed.record.words[1],posed.payload,&mut tint).unwrap();
        let (l,h)=self.shapes[shape as usize].1.bounds;
        let p=self.drawn(posed);
        let (t,q,s)=(p.translation,p.rotation,p.scale);
        let mut v=[0;26];v[..16].copy_from_slice(&view.matrix().map(f32::to_bits));v[16..20].copy_from_slice(&view.viewport());
        let mut r=[0.;5];
        match k::g3_model_draw_box(false,false,&[l.x,l.y,l.z,h.x,h.y,h.z],&[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z],&v,&mut r).unwrap(){
            0=>Some(Placed::new(r[..4].try_into().unwrap(),r[4]).tint(tint)),1=>None,_=>unreachable!()
        }
    }
    fn put(&mut self,changes:&Changes<'_>,out:&mut Records<'_>,(owner,part):(&Owner,u32),solid:Option<&Solid>,key:u64){
        let had=out.record(owner,part);
        let old=had.and_then(|h|h.payload);
        let flags=self.flags();
        let prev=k::g3_solids_previous(flags,had.map_or(0,|h|h.words[1]),had.is_some(),old.is_some(),solid.is_some(),self.effects.is_some()).unwrap();
        let own=if prev&2!=0{
            let matches:Vec<_>=self.materials.iter().map(|p|(*p==old) as u8).collect();
            let q=k::g3_solids_scan(&matches).unwrap();
            assert!(k::g3_solids_work(1,q.detail as u64,cfg!(debug_assertions),&mut self.work).unwrap());
            old.filter(|_|q.status!=0)
        }else{old.filter(|_|prev&1!=0)};
        if prev&8!=0{
            let (e,h)=self.effects.as_mut().unwrap();(h.note_record)(e,out.view(),owner,part,false);
        }
        if prev&4!=0{out.remove(owner,part);}
        let Some(solid)=solid else{
            if let Some(p)=own{out.free_payload(p);}
            return
        };
        let index=match owner{Owner::Entity(e)=>e.index,Owner::Instance{..}=>u32::MAX};
        let mat=solid.material.0 as usize;
        let shape=solid.shape.0;
        let material=k::g3_solids_load(solid.material.0,&self.material_words).unwrap();
        let plan=|private,release,control:&[u32]|k::g3_solids_record(flags,key,shape,solid.material.0,index,control,&material,private,release).unwrap();
        assert_ne!(plan(false,false,&self.control).op,0,
            "a `Solid` names shape {} and material {}, and the producer was given {} and {}: name ones given to `Solids::shape` and `Solids::material`",
            shape,mat,self.shapes.len(),self.materials.len());
        assert!(k::g3_solids_work(2,0,cfg!(debug_assertions),&mut self.work).unwrap());
        let payload=self.payload(out,(owner,solid),own);
        let q=plan(self.materials[mat]!=Some(payload),own.is_some_and(|p|p!=payload),&self.control);
        if let Some((e,h))=&mut self.effects{(h.note_record)(e,out.view(),owner,part,q.op&2!=0);}
        let pose=changes.pose(owner);
        let sort=(self.drawn.as_ref().expect("a registered producer").rule)(q.serial,&pose);
        let draw=Draw::new(sort).payload(payload).words([q.generation,q.target]).ordered_by_pose(true);
        self.shape_order.put(out,(owner,part),shape,pose,draw,had);
        if q.op&4!=0{out.free_payload(own.unwrap());}
    }
    fn payload(&mut self,out:&mut Records<'_>,(owner,solid):(&Owner,&Solid),own:Option<PayloadId>)->PayloadId{
        let flags=self.flags();
        let glows=self.glows.as_ref().filter(|g|g.has(owner));
        let m=&crate::bridge::from_material(k::g3_solids_load(solid.material.0,&self.material_words).unwrap());
        let shared=&mut self.materials[solid.material.0 as usize];
        let over=crate::bridge::over(solid.over);
        let op=k::g3_solids_payload(flags,over.mask,glows.is_some(),shared.is_some(),own.is_some()).unwrap();
        if op&1!=0{*shared=Some(out.payload(&encode(m)));}
        if op&2!=0{return shared.unwrap()}
        let drawn=solid.over.apply(*m);
        check(&drawn,match drawn.alpha{AlphaMode::CutOut(c)=>c,_=>0.});
        let mut bytes=encode(&drawn);
        if op&32!=0{glows.unwrap().write(owner,&mut bytes);}
        match op&28{
            4=>{let p=*shared.get_or_insert_with(||out.payload(&bytes));out.update_payload(p,&bytes);p}
            8=>{let p=own.unwrap();out.update_payload(p,&bytes);p}
            16=>out.payload(&bytes),
            _=>unreachable!()
        }
    }
    fn check<L:Look>(changes:&Changes<'_>,out:&Records<'_>,held:&Option<(Owner,L)>,(name,check):(&str,fn(&L))){
        let kept=held.as_ref().map(|(by,_)|by);
        let removal=kept.is_some_and(|by|changes.of::<L>().any(|(k,v)|k==by&&v.is_none()));
        let mut incoming=None;
        for (owner,value) in changes.of::<L>(){
            let Some(value)=value else{continue};
            let identity=|by:Option<&Owner>|by.map_or(0,|k|if k==owner{1}else{2});
            let op=k::g3_solids_check_light(out.view().is_some(),removal,identity(kept),identity(incoming)).unwrap();
            assert_ne!(op,1,"a view declares a `{name}`: declare it in the world's present (`Present::global`)");
            check(value);
            let by=match op{2=>kept,3=>incoming,_=>None};
            if let Some(by)=by{panic!("two owners declare a `{name}` ({by:?} and {owner:?}): declare one a world");}
            incoming=Some(owner);
        }
    }
    fn light<L:Look+Clone>(changes:&Changes<'_>,out:&mut Records<'_>,held:&mut Option<(Owner,L)>,sky:Option<PayloadId>,(check,late):(fn(&L),bool))->bool{
        let mut changed=false;
        for pass in 0..2{
            for (owner,value) in changes.of::<L>(){
                let same=held.as_ref().is_some_and(|(k,_)|k==owner);
                let found=sky.is_some()&&out.record(owner,SKY_PART).is_some();
                let op=k::g3_solids_light(pass,value.is_some(),same,sky.is_some(),found,late).unwrap();
                if op&1!=0{*held=None;}
                if op&2!=0{out.remove(owner,SKY_PART);}
                if op&8!=0{out.set(owner,SKY_PART,Draw::new(SKY<<56).payload(sky.unwrap()));}
                if op&4!=0{*held=Some((owner.clone(),value.unwrap().clone()));}
                if op&16!=0{check(value.unwrap());}
                changed|=op!=0;
            }
        }
        changed
    }
