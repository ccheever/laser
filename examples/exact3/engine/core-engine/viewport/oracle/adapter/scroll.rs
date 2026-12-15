    pub fn keyboard_policy(&self)->Option<KeyboardPolicy>{
        let id=exact_core_plan::vocab::PropId::InteractiveWidget as u16;
        let b=self.plan.bindings.iter().find(|b|k::ce_viewport_widget(b.kind==exact_plan::BindingKind::Prop,b.id.into(),id.into()).unwrap())?;
        let value=exact_core_plan::literal_value(&self.plan,&b)?;
        match k::ce_keyboard_policy(value.as_str()?.as_bytes()).unwrap(){
            0=>Some(KeyboardPolicy::ResizeContent),1=>Some(KeyboardPolicy::ResizeVisual),
            2=>Some(KeyboardPolicy::Overlay),_=>None
        }
    }
    fn published_scroll(&self,revision:u64,node:u32)->Option<exact_core::SlotId>{
        let snapshot=self.view.scene.snapshot();
        let item=snapshot.item(node)?;
        if !k::ce_viewport_published(revision,snapshot.header.revision,self.view.status.dirty(),self.view.status.recovering(),
            item.node.flags&exact_scene::flag::SCROLLS!=0).unwrap(){return None}
        self.session.as_ref()?.shown_target(&self.view.numbers,node,item.node.generation)
    }
    pub fn scroll_padding(&self,revision:u64,node:u32)->Option<SafeAreaInsets>{
        self.scroll_clearance(revision,node).map(|c|c.credit)
    }
    pub fn scroll_clearance(&self,revision:u64,node:u32)->Option<exact_engine_api::ScrollClearance>{
        let slot=self.published_scroll(revision,node)?;
        let core=self.session.as_ref()?.core();
        let style=core.computed_style(slot)?;
        let (used,limits)=core.layout_driver()?.scroll_padding(slot);
        let direct=style.window_inset_padding();
        let safe=self.window.layout_env().safe_area;
        let mut padding=[0;4];
        let mut credit=[0;4];
        for i in 0..4 {
            let r=k::ce_scroll_clearance(matches!(style.padding[i],exact_core::style_ir::StyleValue::Math(_)),used[i],limits[i],direct[i],safe[i].to_bits()).unwrap();
            padding[i]=r as u32;
            credit[i]=(r>>32) as u32;
        }
        Some(exact_engine_api::ScrollClearance{padding:transport::insets(&padding),credit:transport::insets(&credit)})
    }
    fn viewport_edges(edges:[i32;4])->SafeAreaInsets {
        let mut d=[0;4];
        assert!(k::ce_local_safe_area(&edges,&mut d).unwrap());
        transport::insets(&d)
    }
    pub fn scroll_terms(&self,revision:u64,node:u32)->Option<exact_engine_api::ScrollTerms>{
        let slot=self.published_scroll(revision,node)?;
        let env=self.window.layout_env();
        let mut d=[0;6];
        if !k::core_owner_from_points(env.viewport[0].to_bits(),env.viewport[1].to_bits(),
            &env.safe_area.map(f32::to_bits),&mut d).unwrap(){return None}
        let document=exact_core_plan::OwnerBlock{
            size:Constraints::new(d[0] as _,d[1] as _),
            band:core::array::from_fn(|i|d[2+i] as _),
            cover:true,keyboard:None,reserved:0,minimum_margins:None,regions:None
        };
        let (overlap,reach,gap,local)=self.session.as_ref()?.port_observation(slot,Some(document))?;
        let bits=k::ce_scroll_terms(self.keyboard_policy().map_or(3,|p|p as _),env.keyboard_height.to_bits(),
            env.keyboard_gap.to_bits(),local.is_some(),local.unwrap_or_default(),gap).unwrap();
        Some(exact_engine_api::ScrollTerms{reach:Self::viewport_edges(reach),overlap:Self::viewport_edges(overlap),
            keyboard:SafeAreaInsets{bottom:f32::from_bits(bits),..Default::default()}})
    }
    pub fn local_safe_area(&self,target:ContentOwnerId)->Option<SafeAreaInsets>{
        let session=self.session.as_ref()?;
        let slot=session.shown_target(&self.view.numbers,target.node,target.generation)?;
        Some(Self::viewport_edges(session.local_safe_area(slot)?))
    }

    pub fn keyboard_settled(&mut self,height:f32)->Verdict{
        let kind=exact_plan::EventKind::Keyboardgeometrychange;
        let root=self.view.sites.roots.first().copied();
        let handler=root.and_then(|r|self.session.as_ref()?.handler(r,kind)).is_some();
        let e=self.window.env.as_ref();
        let status=k::ce_keyboard_settled(height.to_bits(),e.map_or(0,|v|v.env.keyboard_height.to_bits()),
            e.map_or(0,|v|v.announced_keyboard.to_bits()),e.is_some(),handler).unwrap();
        if status!=32 {return verdict(status)}
        use exact_plan::Value;
        let payload=Value::record(vec![Value::Number(f64::from(height))]);
        let result=self.deliver_action(root.unwrap(),kind,Some(payload),&mut Vec::new());
        if let Some(e)=self.window.env.as_mut(){
            e.announced_keyboard=f32::from_bits(k::ce_viewport_announcement(height.to_bits(),e.announced_keyboard.to_bits(),result as _).unwrap());
        }
        result
    }
