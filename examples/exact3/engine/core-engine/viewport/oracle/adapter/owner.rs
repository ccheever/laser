    pub fn update_controller_regions(&mut self,owner:ContentOwnerId,report:OwnerSample,keyboard:Option<f32>,minimum:[f32;2],regions:exact_engine_api::LayoutRegions)->Verdict {
        self.report_owner(owner,Some(report),keyboard,Some(minimum),Some(regions))
    }
    fn report_owner(&mut self,owner:ContentOwnerId,report:Option<OwnerSample>,keyboard:Option<f32>,minimum:Option<[f32;2]>,regions:Option<exact_engine_api::LayoutRegions>)->Verdict {
        let r=report.unwrap_or_default();
        let mut s=[0u32;36];
        s[..5].copy_from_slice(&[owner.node,owner.generation,report.is_some() as _,r.width.to_bits(),r.height.to_bits()]);
        s[5..9].copy_from_slice(&transport::edges(r.safe_area));
        s[9..13].copy_from_slice(&[r.cover,keyboard.is_some() as _,keyboard.unwrap_or_default().to_bits(),minimum.is_some() as _]);
        s[13..15].copy_from_slice(&minimum.unwrap_or_default().map(f32::to_bits));
        let reg=regions.unwrap_or_default();
        s[15]=reg.present as _;
        for (row,band) in s[16..].chunks_exact_mut(4).zip(reg.edges) {
            row.copy_from_slice(&band.map(f32::to_bits));
        }
        let mut d=[0;36];
        let status=k::ce_update_controller_regions(&s,&mut d).unwrap();
        if status!=32 {return verdict(status)}
        let next=(d[2]!=0).then(||exact_core_plan::OwnerBlock{
            size:Constraints::new(d[3] as _,d[4] as _),band:std::array::from_fn(|i|d[5+i] as _),
            cover:d[9]!=0,keyboard:(d[10]!=0).then_some(d[11] as _),reserved:0,
            minimum_margins:(d[12]!=0).then_some([d[13] as _,d[14] as _]),
            regions:(d[15]!=0).then(||std::array::from_fn(|i|std::array::from_fn(|j|d[16+4*i+j] as _)))
        });
        let resize=k::ce_viewport_resize_content(keyboard.is_some(),self.keyboard_policy().map_or(3,|p|p as _)).unwrap();
        self.drain();
        let Some(session)=&mut self.session else{return Verdict::Idle};
        let Some(slot)=session.shown_target(&self.view.numbers,d[0],d[1]) else{return Verdict::AppRefused};
        let reader=session.reader();
        let Some(row)=reader.get(slot) else{return Verdict::AppRefused};
        let navigation=matches!(row.properties.owned(exact_core::scene_delta::StringProperty::NavigationKey),Ok(Some(_)));
        let snapshot=self.view.scene.snapshot();
        #[cfg(exact_native)]
        let (held,results)=(session.has_content_owner(slot),snapshot.rows::<exact_scene::ChromeItem>().values().map(|(item,_)|item.results).collect::<Vec<_>>());
        #[cfg(not(exact_native))]
        let (held,results)=(false,[]);
        if !k::ce_viewport_mounted(d[0],d[2]!=0,row.layout.and_then(|l|l.parent).is_some(),navigation,cfg!(exact_native),held,&results).unwrap(){
            return Verdict::AppRefused
        }
        let epoch=reader.epoch();
        let entries=snapshot.rows::<exact_scene::Entry>();
        let pairs=entries.values().flat_map(|(e,_)|[e.node,e.modal_group]).collect::<Vec<_>>();
        let index=k::ce_viewport_modal(d[0],&pairs).unwrap();
        let route=index.checked_sub(1).map(|i|entries.values().nth(i as usize).unwrap().0.route);
        let response=session.update_owner(slot,next,route,resize);
        let result=verdict(k::ce_viewport_owner_finish(response.is_ok(),response.unwrap_or(false),epoch,session.reader().epoch()).unwrap());
        if result==Verdict::Accepted {self.view.status.changed(false);}
        result
    }
