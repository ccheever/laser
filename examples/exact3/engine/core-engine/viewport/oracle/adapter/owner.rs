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
        let Some(session)=&mut self.session else{
            return verdict(k::ce_viewport_target(false,false,false).unwrap())
        };
        let Some(slot)=session.shown_target(&self.view.numbers,d[0],d[1]) else{
            return verdict(k::ce_viewport_target(true,false,false).unwrap())
        };
        let reader=session.reader();
        let row=reader.get(slot);
        let admitted=k::ce_viewport_target(true,true,row.is_some()).unwrap();
        if admitted!=32 {return verdict(admitted)}
        let row=row.unwrap();
        let navigation=matches!(row.properties.owned(exact_core::scene_delta::StringProperty::NavigationKey),Ok(Some(_)));
        let snapshot=self.view.scene.snapshot();
        #[cfg(exact_native)]
        let held=session.has_content_owner(slot);
        #[cfg(not(exact_native))]
        let held=false;
        let parent=row.layout.and_then(|l|l.parent).is_some();
        let mount=k::ce_viewport_mount_request(d[0],d[2]!=0,parent,navigation,cfg!(exact_native),held).unwrap();
        match mount {
            32=>{}
            #[cfg(exact_native)]
            33=>{
                let items=snapshot.rows::<exact_scene::ChromeItem>();
                let mut results=items.values();
                if !results.any(|(item,_)|k::ce_viewport_mounted(d[0],d[2]!=0,parent,navigation,true,held,&[item.results]).unwrap()){
                    return Verdict::AppRefused
                }
            }
            _=>return verdict(mount)
        }
        let epoch=reader.epoch();
        let entries=snapshot.rows::<exact_scene::Entry>();
        let route=entries.values().find_map(|(e,_)|
            (k::ce_viewport_modal(d[0],&[e.node,e.modal_group]).unwrap()!=0).then_some(e.route));
        let response=session.update_owner(slot,next,route,resize);
        let result=verdict(k::ce_viewport_owner_finish(response.is_ok(),response.unwrap_or(false),epoch,session.reader().epoch()).unwrap());
        if result==Verdict::Accepted {self.view.status.changed(false);}
        result
    }
