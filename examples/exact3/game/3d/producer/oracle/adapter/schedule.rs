use super::*;
use crate::cascade::NAMES;
use exact_game_core::Tick;
fn max_tick(a:Option<Tick>,b:Option<Tick>)->Option<Tick>{
    match k::g3_solids_until(a.map_or(0,|x|x.0),b.map_or(0,|x|x.0),a.is_some(),b.is_some()).unwrap(){
        1=>a,2=>b,_=>None
    }
}
macro_rules! moving { (moving)=>{true}; (rigid)=>{false}; }
macro_rules! horizon {
    (rigid,$this:ident,$view:ident)=>{None};
    (moving,$this:ident,$view:ident)=>{$this.models.as_ref().and_then(|(m,_)|m.until($view))};
}
macro_rules! socket_fit {
    (rigid,$this:ident,$l:ident,$h:ident,$a:ident,$at:ident,$s:ident,$out:ident)=>{($h.fit)($l,$a,$at,$s,None,$out)};
    (moving,$this:ident,$l:ident,$h:ident,$a:ident,$at:ident,$s:ident,$out:ident)=>{
        if let Some((m,_))=&$this.models{
            let mut query=|v,o:&Owner|m.light(v,o,($at.tick,$at.phase));
            ($h.fit)($l,$a,$at,$s,Some(&mut query),$out)
        }else{($h.fit)($l,$a,$at,$s,None,$out)}
    };
}
macro_rules! lamp_frame {
    (rigid,$this:ident,$l:ident,$h:ident,$at:ident,$out:ident,$s:ident)=>{($h.frame)($l,$at,$out,$s)};
    (moving,$this:ident,$l:ident,$h:ident,$at:ident,$out:ident,$s:ident)=>{
        if let Some((m,_))=&$this.models{m.lamps($l,$h,$at,$out,$s)}
        else{($h.frame)($l,$at,$out,$s)}
    };
}
macro_rules! socket_report {
    (rigid,$this:ident,$op:ident,$v:ident,$p:ident,$scope:ident,$time:ident)=>{};
    (moving,$this:ident,$op:ident,$v:ident,$p:ident,$scope:ident,$time:ident)=>{
        if $op&8!=0{
            if let Some(matrix)=$this.models.as_ref().unwrap().0.light($scope,$p.owner,$time){
                let mut camera=[0;26];
                camera[..16].copy_from_slice(&$v.matrix().map(f32::to_bits));
                camera[16..20].copy_from_slice(&$v.viewport());
                let mut r=[0.;5];
                return match k::g3_solids_socket(matrix?.0.as_flattened(),&camera,&mut r).unwrap(){
                    0=>Some(Placed::new(r[..4].try_into().unwrap(),r[4])),1=>None,_=>unreachable!()
                }
            }
        }
    };
}
macro_rules! attach {
    (rigid,$this:ident,$out:ident,$owner:ident,$part:ident)=>{};
    (moving,$this:ident,$out:ident,$owner:ident,$part:ident)=>{
        {
            let model=$out.record($owner,1);
            let stand=$out.record($owner,$part);
            let [a,b]=stand.map_or([0;2],|s|s.words);
            let q=k::g3_solids_stand(stand.map_or(0,|s|s.sort),a,b,model.map_or(0,|m|m.words[1]),
                model.and_then(|m|m.payload).map_or(0,|p|p.index()),model.is_some()&&stand.is_some()).unwrap();
            if let Some((m,_))=&$this.models{m.stand($out.view(),$owner,q.status&2!=0);}
            if q.status&4!=0{
                let s=stand.unwrap();
                $out.set($owner,$part,Draw::new(s.sort).ordered_by_pose(true)
                    .payload(s.payload.expect("stand payload")).words([q.completed as u32,q.detail]));
            }
        }
    };
}
macro_rules! producer {
    ($kind:ident, $mode:ty; $($generic:tt)*) => {
impl $($generic)* Solids<$mode>{
    fn features(&self)->u32{
        #[cfg(debug_assertions)]
        let seeds=(self.shadow_quality_fault.is_some(),self.lamps.as_ref().is_some_and(|(l,_)|l.seed.is_some()));
        #[cfg(not(debug_assertions))]
        let seeds=(false,false);
        [self.shadows.is_some(),self.panes.is_some(),self.models.is_some(),self.lamps.is_some(),
         self.local_shadows.is_some(),self.glows.is_some(),self.effects.is_some(),self.cloud_shadow.is_some(),
         self.ibl.is_some(),self.bounce.is_some(),self.high(),seeds.0,seeds.1,self.sockets(),moving!($kind)]
         .into_iter().enumerate().fold(0,|m,(i,on)|m|((on as u32)<<i))
    }
}
impl $($generic)* Producer for Solids<$mode>{
    fn register(&mut self,r:&mut Registrar<'_>){
        let mask=self.features();
        let mut ops=[0;48];
        let flags=self.flags();
        let n=k::g3_solids_register(mask,flags,&mut self.control,&mut ops).unwrap();
        let mut chosen=[0;3];
        let sel=k::g3_solids_selection(mask,self.shadows.map_or(0,|(s,_)|s.cascades),flags,&mut chosen).unwrap();
        let filter=if sel&1!=0{Filter::Nearest}else{Filter::Linear};
        let rule:fn(u64,&Pose)->u64=if sel&2!=0{unhanded}else{handed};
        let mut pipelines=Vec::new();
        let mut at=[[0,4,0];2];
        let mut initial=[0;PAYLOAD];
        let mut geo=None;
        for &op in &ops[..n as usize]{
            match op{
                1=>{r.name("solids");self.shape_order.install(r,&self.shapes,mask&8192!=0);}
                2=>{r.look::<Solid>();r.look::<Sun>();r.look::<Fill>();r.look::<Environment>();}
                3=>r.shader_part(1,&chosen),
                4=>r.shader_part(17,&[1]),
                #[cfg(debug_assertions)]
                5=>r.shader_part(18,&[self.shadow_quality_fault.unwrap() as u32]),
                6=>r.shader_part(9,&[flags as u32,(flags>>32) as u32]),
                #[cfg(debug_assertions)]
                7=>r.shader_part(10,&[self.lamps.as_ref().unwrap().0.seed.unwrap() as u32]),
                8=>r.payload(PAYLOAD),
                9=>(self.lamps.as_ref().unwrap().1.register)(r),
                10=>{let (a,h)=self.local_shadows.as_ref().unwrap();(h.register)(a,r,self.shadows.map(|(s,_)|s),filter);}
                11=>self.glows.as_ref().unwrap().register(r),
                12=>r.shader_part(2,&[]),
                13=>r.shader_part(14,&[1]),
                14=>{let (mut m,h)=self.models.take().unwrap();(h.register)(&mut m,self,r);self.models=Some((m,h));}
                15=>initial=self.lights(),
                16=>self.bounce.as_mut().unwrap().register(r,&mut self.light,&initial),
                17=>{let (fx,h)=self.effects.as_mut().unwrap();fx.timber=self.control[9]!=0;(h.register)(fx,r,&mut self.light,&initial);}
                18=>{let (c,h)=self.cloud_shadow.as_mut().unwrap();(h.register)(c,r,&mut self.light,&initial);}
                19=>{let (i,h)=self.ibl.as_mut().unwrap();(h.register)(i,r,&mut self.light,&initial);}
                20=>{exact_game_render_core::shader_baked_or!(r,self.text());}
                21=>r.poses(),
                22=>r.pose_order(rule),
                23=>panic!("a `Solids` producer has no shape: give it one (`Solids::shape`) before it is added"),
                24=>{
                    let ranges=k::g3_solids_ranges(0,&self.control).unwrap();
                    assert_eq!(ranges.status,0);
                    let mut vertices=std::mem::take(&mut self.vertices);
                    let mut indices=std::mem::take(&mut self.indices);
                    indices.resize(ranges.remaining as usize,0);
                    for (_,h) in &mut self.shapes{
                        let q=k::g3_solids_ranges(h.first_index,&self.control).unwrap();
                        assert_eq!(q.status,0);h.reversed=q.detail;
                    }
                    vertices.resize(ranges.completed as usize,0);
                    let mut corners=vec![0;24];
                    assert!(k::g3_solids_geometry(self.control[4],&mut indices,&mut corners).unwrap());
                    geo=Some((r.geometry(&LAYOUT,vertices,Some(indices)),r.geometry(&[VertexFormat::Float32x2],corners,None)));
                }
                25=>panic!("a material is blended and the producer draws no panes: tell it it does (`Solids::panes`) before it is added"),
                32..=35=>pipelines.push(r.pipeline(self.colour(op as usize-32,["lit_opaque","lit_cutout"][(op as usize-32)/2]))),
                36..=39=>pipelines.push(r.pipeline(self.depth(op as usize-36))),
                27=>{
                    let (s,p)=self.shadows.unwrap();
                    at[1]=[pipelines.len(),pipelines.len()+4,0];
                    (p.declare)(self,r,(&s,filter),&mut pipelines);
                }
                28=>(self.panes.unwrap().declare)(self,r,&mut pipelines,&mut at),
                29=>{
                    let sky=Pipeline::new(Role::Color,"lit_sky_vertex",&[VertexFormat::Float32x2])
                        .fragment("lit_sky_fragment").depth_write(false).linear();
                    let (solids,triangle)=geo.take().unwrap();
                    self.drawn=Some(Drawn{pipelines:std::mem::take(&mut pipelines),at,sky:r.pipeline(sky),solids,triangle,rule});
                }
                _=>unreachable!()
            }
        }
    }
    fn fit(&mut self,at:&FrameAt,out:&mut Fitted<'_>){
        let mut ops=[0;5];
        let n=k::g3_solids_frame(self.features(),0,&mut ops).unwrap();
        for &op in &ops[..n as usize]{
            match op{
                1=>(self.shadows.unwrap().1.fit)(self,at,out),
                2=>{
                    let s=self.shadows.map(|(s,_)|s);
                    let (local,h)=self.local_shadows.as_mut().unwrap();
                    let (lamps,_)=self.lamps.as_mut().unwrap();
                    socket_fit!($kind,self,local,h,lamps,at,s,out);
                }
                _=>unreachable!()
            }
        }
    }
    fn frame(&mut self,at:&FrameAt,out:&mut exact_game_render_core::FrameData<'_>){
        let mut ops=[0;5];let n=k::g3_solids_frame(self.features(),1,&mut ops).unwrap();
        for &op in &ops[..n as usize]{
            match op{
                3=>self.models.as_ref().unwrap().0.frame(at,out),
                4=>{
                    let s=self.shadows.map(|(s,_)|s);
                    let (l,h)=self.lamps.as_mut().unwrap();
                    lamp_frame!($kind,self,l,h,at,out,s);
                }
                5=>{let (l,h)=self.local_shadows.as_mut().unwrap();(h.frame)(l,at,out);}
                _=>unreachable!()
            }
        }
    }
    fn until(&self,view:ViewId)->Option<Tick>{
        let a=horizon!($kind,self,view);
        let b=self.effects.as_ref().and_then(|(e,h)|(h.until)(e,view));
        let c=self.cloud_shadow.as_ref().and_then(|(c,h)|(h.until)(c));
        max_tick(max_tick(a,b),c)
    }
    fn forget_view(&mut self,view:ViewId){
        let mut ops=[0;5];let n=k::g3_solids_frame(self.features(),2,&mut ops).unwrap();
        for &op in &ops[..n as usize]{
            match op{
                3=>self.models.as_ref().unwrap().0.forget(view),
                4=>{let (l,h)=self.lamps.as_mut().unwrap();(h.forget)(l,view);}
                5=>{let (l,h)=self.local_shadows.as_mut().unwrap();(h.forget)(l,view);}
                6=>{let (e,h)=self.effects.as_mut().unwrap();(h.forget_view)(e,view);}
                7=>(self.shadows.unwrap().1.forget)(self,view),
                _=>unreachable!()
            }
        }
    }
    fn sync(&mut self,changes:&Changes<'_>,out:&mut Records<'_>){
        let mut ops=[0;24];
        let casts=changes.of::<Sun>().any(|(_,s)|s.is_some_and(|s|s.shadows));
        let flags=self.flags();
        let n=k::g3_solids_sync(self.features(),flags,casts,&mut ops).unwrap();
        let q=k::g3_solids_sync_options(flags,0,false).unwrap();
        let late=q.status&1!=0;
        let part=q.detail;
        let mut changed=false;
        let rule=self.drawn.as_ref().expect("a registered producer").rule;
        let stand=|o:&Records<'_>,by:&Owner|o.record(by,part).map(|r|r.sort).filter(|&s|k::g3_solids_stand(s,0,0,0,0,false).unwrap().status&1!=0);
        for &op in &ops[..n as usize]{
            match op{
                1=>Self::check(changes,out,&self.sun,("Sun",check_sun)),
                2=>Self::check(changes,out,&self.fill,("Fill",check_fill)),
                3=>Self::check(changes,out,&self.environment,("Environment",check_environment)),
                4=>panic!("a `Sun` casts shadows and the producer has no cascades: give it some (`Solids::shadows`), or declare the sun with `shadows(false)`"),
                5=>{let (l,h)=self.lamps.as_mut().unwrap();(h.sync)(l,changes,out);}
                6=>{let (l,h)=self.local_shadows.as_mut().unwrap();(h.sync)(l,changes,out);}
                7=>{let (e,h)=self.effects.as_mut().unwrap();(h.sync)(e,changes,out);}
                8=>(self.models.as_ref().unwrap().1.sync_effects)(&mut self.effects.as_mut().unwrap().0,changes,out.view()),
                9=>{let (c,h)=self.cloud_shadow.as_mut().unwrap();(h.sync)(c,changes,out);}
                10=>self.bounce.as_mut().unwrap().sync(changes,out),
                11=>{
                    let initial=self.lights();
                    let light=*self.light.get_or_insert_with(||out.payload(&initial));
                    assert_eq!(k::g3_solids_sync_options(flags,light.index(),false).unwrap().status&2,0,
                        "the lights' payload is the producer's first, which the shader reads at 0");
                }
                12=>changed|=Self::light(changes,out,&mut self.sun,None,(check_sun,late)),
                13=>changed|=Self::light(changes,out,&mut self.fill,None,(check_fill,late)),
                14=>changed|=Self::light(changes,out,&mut self.environment,self.light,(check_environment,late)),
                15=>if k::g3_solids_sync_options(flags,0,changed).unwrap().status&4!=0{
                    out.update_payload(self.light.unwrap(),&self.lights());
                }
                16=>for (id,p) in self.materials.iter().enumerate(){
                    if let Some(p)=p{
                        let m=crate::bridge::from_material(k::g3_solids_load(id as u32,&self.material_words).unwrap());
                        out.update_payload(*p,&encode(&m));
                    }
                },
                17=>{
                    let mut rows=Vec::new();
                    let (m,h)=self.models.as_ref().unwrap();
                    (h.sync)(m,changes,out,rule,&mut rows);
                    for (owner,solid,key) in &rows{
                        let old=stand(out,owner);
                        self.put(changes,out,(owner,part),solid.as_ref(),*key);
                        attach!($kind,self,out,owner,part);
                        let (m,h)=self.models.as_ref().unwrap();
                        (h.count)(m,old,stand(out,owner));
                    }
                }
                18=>{
                    let (m,h)=self.models.as_ref().unwrap();
                    for (owner,pose) in changes.changed_poses(){
                        if let Some(old)=stand(out,owner){(h.count)(m,Some(old),Some(rule(old,pose)));}
                    }
                }
                19=>for (owner,_) in changes.of::<crate::AtJoint>(){attach!($kind,self,out,owner,part);},
                20=>{
                    let again=self.glows.as_mut().unwrap().sync(changes);
                    for (owner,solid) in &again{
                        self.put(changes,out,(owner,SOLID_PART),Some(solid),0);
                        self.glows.as_mut().unwrap().solid(owner,Some(solid));
                    }
                }
                21=>for (owner,solid) in changes.of::<Solid>(){
                    self.put(changes,out,(owner,SOLID_PART),solid,0);
                    if let Some(g)=&mut self.glows{g.solid(owner,solid);}
                }
                _=>unreachable!()
            }
        }
    }
    fn draw(&self,role:Role,pass:&mut Pass<'_>){
        let d=self.drawn.as_ref().expect("a registered producer");
        let q=k::g3_solids_draw(self.features(),role==Role::Color,matches!(pass.target(),PassTarget::Linear(..)),
             NAMES.contains(&pass.name()),pass.name()==crate::local_shadows::ATLAS_NAME,pass.reads(NAMES[0]),self.draw_sky).unwrap();
        if q.op==0{return}
        let selection=[q.first as usize,q.count as usize];
        if q.op&2!=0{let (m,h)=self.models.as_ref().unwrap();(h.draw)(m,self,role,pass,selection);}
        let occupied=pass.sort_key_prefixes().map_while(|key|{
            let shape=k::g3_solids_prefix(key).unwrap();
            (shape!=u32::MAX).then_some((u64::from(key>>24),shape as usize))
        });
        self.batches((role,pass),selection,0,occupied);
        if q.op&4!=0{pass.draw(Batch::new(d.sky,d.triangle).keys(q.serial..q.offset));}
    }
    fn report(&self,view:&ViewMath,out:&mut Reported<'_>){
        let mask=self.features();
        if k::g3_solids_report(mask,0).unwrap()&2!=0{
            let (m,h)=self.models.as_ref().unwrap();(h.report)(m,self,view,out);
        }
        let scope=out.view();let time=out.frame_time();
        out.each(|posed|{
            let op=k::g3_solids_report(mask,posed.record.sort).unwrap();
            if op&4!=0{
                socket_report!($kind,self,op,view,posed,scope,time);
                if let Some(p)=(self.lamps.as_ref().unwrap().1.report)(posed,view){return Some(p)}
            }
            if op&1!=0{self.place(view,posed)}else{None}
        });
    }
    fn layer(&mut self,binding:u32,layer:u32)->&mut [u8]{
        let q=k::g3_solids_layer(self.features(),binding,layer).unwrap();
        assert_eq!(q.status,0,"registered model pool");
        let (m,h)=self.models.as_mut().unwrap();(h.layer)(m,q.detail,q.completed as u32)
    }
}
    };
}
producer!(rigid, (););
producer!(moving, M; <M: models::Moving>);
