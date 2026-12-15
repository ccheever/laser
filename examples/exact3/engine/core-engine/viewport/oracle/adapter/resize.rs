    fn viewport_row(&self)->[u32;64] {
        let w=&self.window;
        let e=w.layout_env();
        let mut row=[0;64];
        let s=ViewportSample{preferences:w.preferences(),..from_core_env(&e,w.font_points())};
        row[..55].copy_from_slice(&transport::pack(s));
        row[55]=e.keyboard_gap.to_bits();
        row[56]=w.env.is_some() as _;
        row[57]=w.points.is_some() as _;
        row[58]=w.viewport.width as _;
        row[59]=w.viewport.height as _;
        row[60..].copy_from_slice(&w.insets.map(|v|v as u32));
        row
    }

    #[cfg(not(exact_core_no_std))]
    pub(super) fn resize_recorded_viewport(&mut self,v:Viewport,at:Option<Arrival>)->(Verdict,Option<Arrival>){
        if k::ce_resize_recorded_viewport(at.is_some(),at.map_or(0.,|a|a.ms())).unwrap()!=32 {
            return (Verdict::AppRefused,None)
        }
        let (r,t)=self.viewport_call(5,ViewportSample::from_viewport(v),0.,at);
        (verdict(k::ce_resize_viewport_posted(r as _).unwrap()),t)
    }
    pub(super) fn resize_viewport<const WITH_INSETS:bool>(&mut self,v:Viewport,insets:Option<[i32;4]>)->Verdict {
        let mut s=ViewportSample::from_viewport(v);
        if WITH_INSETS {
            if let Some(edges)=insets {
                s.safe_area=transport::insets(&edges.map(|u|k::ce_state_points(u).unwrap()));
                return self.viewport_call(3,s,0.,None).0;
            }
        }
        self.viewport_call(0,s,0.,None).0
    }
    #[cfg(not(exact_core_no_std))]
    pub(super) fn resize_viewport_posted(&mut self,v:Viewport)->Verdict {
        let r=self.viewport_call(4,ViewportSample::from_viewport(v),0.,None).0;
        verdict(k::ce_resize_viewport_posted(r as _).unwrap())
    }
    pub fn resize_with_sample(&mut self,s:ViewportSample)->Verdict {self.viewport_call(1,s,0.,None).0}
    pub fn resize_placed(&mut self,s:ViewportSample,gap:f32)->Verdict {self.viewport_call(2,s,gap,None).0}

    fn viewport_call(&mut self,op:u32,s:ViewportSample,gap:f32,recorded:Option<Arrival>)->(Verdict,Option<Arrival>){
        if k::ce_viewport_drain(op,false).unwrap(){ self.drain(); }
        self.log.resize_refused=None;
        let mut w=self.viewport_row();
        let input=transport::pack(s);
        let mut d=[0;68];
        let status=match op {
            1=>k::ce_resize_with_sample(&w,&input,&mut d),
            2=>k::ce_resize_placed(&w,&input,gap.to_bits(),&mut d),
            3=>k::ce_resize_with_insets(&w,&input,&mut d),
            _=>k::ce_resize_viewport(&w,&input,&mut d),
        }.unwrap();
        if status!=32 {
            if status==33 {self.log.resize_refused=Some(LayoutRefusalKey::FontRange);}
            return (Verdict::AppRefused,None);
        }
        let next=Constraints::new(d[58] as _,d[59] as _);
        let body=BodyFont::from_points(f32::from_bits(d[9])).unwrap();
        let candidate=transport::unpack(&d);
        let viewport=candidate.viewport();
        let points=[viewport.width,viewport.height];
        let mut env=to_core_env(&candidate);
        env.keyboard_gap=f32::from_bits(d[55]);
        let geometry=routing::viewport_geometry_from_fold(next,&env.fold);
        let old=self.window.viewport;
        let split=k::ce_viewport_split(d[66]!=0,ROUTES,geometry!=self.window.split_geometry(),
            routing::width_class(next)!=routing::width_class(old),
            routing::split_thresholds_crossed(&self.plan,old,next)).unwrap();
        let linked=self.links.styles.is_some_and(|s|s.insets.is_some());
        let turn=k::ce_viewport_turn(&d,linked,split,recorded.is_some()).unwrap();
        if turn==0 {return (Verdict::Idle,None);}
        if k::ce_viewport_drain(op,true).unwrap(){self.drain();}
        #[cfg(all(feature="development",not(exact_core_no_std),not(exact_core_product)))]
        let previous=self.inspect.dev.as_mut().map(|dev|core::mem::replace(&mut dev.viewport,viewport));
        #[cfg(not(exact_core_no_std))]
        let now=recorded.map(|at|at.ms()).or_else(||self.read_live_now());
        let insets=std::array::from_fn(|i|d[60+i] as i32);
        let mut published=false;
        let mut error=0;
        if let Some(session)=&mut self.session {
            #[cfg(not(exact_core_no_std))]
            if let Some(now)=now {
                let by=k::ce_viewport_advance(now,session.now()).unwrap();
                if by>0. {let _=session.advance(by);}
                session.set_change_key(Some(now));
            }
            let epoch=session.reader().epoch();
            let roots=&self.view.sites.roots;
            let result=match turn {
                1=>session.resize_sample(roots,next,body,points),
                2=>session.resize_sample_using(roots,next,body,points,|t|t.set_safe_area(insets)),
                3=>session.resize_sample_using(roots,next,body,points,|t|t.set_layout_env(env)),
                4=>session.resize_env_sample(roots,next,body,exact_core_plan::viewport_data::Sample {
                    preferences:candidate.preferences,..exact_core_plan::viewport_data::Sample::from_env(&env)
                },linked.then_some(env),ROUTES.then_some(geometry)),
                5=>Ok(()),
                _=>unreachable!()
            };
            #[cfg(not(exact_core_no_std))]
            session.set_change_key(None);
            published=session.reader().epoch()!=epoch;
            if let Err(e)=result {
                error=match e {
                    exact_core_plan::ActionError::Core(c)=>{
                        if let CoreVerdict::Refused(RefusalCause::Fault(CoreFault::LayoutRefused(key)))=c {
                            self.log.resize_refused=Some(key);
                        }
                        2
                    }
                    _=>1
                };
            }
        }
        let action=k::ce_viewport_finish(&d,self.session.is_some(),published,split,recorded.is_some(),DATA,error).unwrap();
        let result=verdict(action&255);
        if !k::ce_viewport_commit(&d,action,&mut w).unwrap() {
            #[cfg(all(feature="development",not(exact_core_no_std),not(exact_core_product)))]
            if let (Some(dev),Some(prev))=(&mut self.inspect.dev,previous){dev.viewport=prev;}
            return (result,None)
        }
        if action&1024!=0 {
            routing::reproject::<DATA,ROUTES,SELECT>(&self.plan,self.session.as_mut().unwrap(),
                geometry,&mut self.url,&mut self.view.entries,&self.view.covered);
        }
        if action&2048!=0 {
            self.work_events();
            #[cfg(not(exact_core_no_std))]
            self.retire_clock_arm();
        }
        if action&512!=0 {self.view.status.changed(action&1024!=0);}
        self.window.viewport=Constraints::new(w[58] as _,w[59] as _);
        self.window.body=body;
        self.window.points=self.window.points.map(|_|points);
        self.window.insets=std::array::from_fn(|i|w[60+i] as i32);
        if w[56]!=0 {
            let announced_keyboard=self.window.env.as_ref().map_or(0.,|b|b.announced_keyboard);
            self.window.env=Some(Box::new(state::BoxedEnv{announced_keyboard,env,preferences:w[6],font:viewport.font}));
        }
        #[cfg(not(exact_core_no_std))]
        let arrival=recorded.or_else(||now.and_then(|t|Arrival::try_from(t).ok()));
        #[cfg(exact_core_no_std)]
        let arrival=None;
        (result,arrival.filter(|_|result==Verdict::Accepted))
    }
