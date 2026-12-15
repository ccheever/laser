pub(crate) static HOOKS:Hooks=Hooks{
    register:|state,r,shadows,filter|{
        let (n,size)=shadows.map_or((0,0),|s|(s.cascades,s.size));
        let q=k::g3_atlas_register(&state.config.raw(),n,size,n).unwrap();
        r.look::<LampShadow>();
        r.shader_part(q.op,&[q.first]);
        if state.seed!=0 {r.shader_part(20,&[state.seed-1]);}
        r.frame_buffer(q.generation,q.count.into(),Stages::Fragment);
        let mut targets=[([0u32;2],false);4];
        for i in 0..=n {
            let t=k::g3_atlas_register(&state.config.raw(),n,size,i).unwrap();
            targets[t.target as usize]=([t.offset as u32;2],t.first!=0);
        }
        r.depth_targets(DEPTH_NAMES[n as usize],&targets[..=n as usize]);
        if q.serial!=0{r.comparison_sampler(q.serial as u32,filter);}
    },
    read:|pipeline,cascades|pipeline.samples(cascades,ATLAS_NAME,Sampled::Depth),
    #[cfg(not(exact_baked_shaders))]
    text:|state,cascades,out|{
        let shader=crate::text::shader!("local_shadows.wgsl");
        let mut dst=vec![0;2*(out.len()+shader.len())+1024];
        let mut work=vec![0;dst.len()];
        let n=k::g3_atlas_text(out.as_bytes(),shader.as_bytes(),cascades,state.seed,&mut dst,&mut work).unwrap();
        assert_ne!(n,u32::MAX);dst.truncate(n as usize);*out=String::from_utf8(dst).unwrap();
    },
    sync:sync_local_shadows,
    fit:fit_local_shadows,
    frame:frame_local_shadows,
    forget:|state,view|{
        let i=k::g3_lamp_view(view.0,true,&mut state.ids).unwrap();
        if i!=u32::MAX{state.views.remove(i as usize);}
        state.commit(&[],0,false,Some(view));
    }
};
macro_rules! local_shadows_impl {
    ($mode:ty; $($generic:tt)*) => {
        impl $($generic)* Solids<$mode>{
            pub fn local_shadows(&mut self,config:LocalShadows){
                self.unregistered("local_shadows",0);
                config.validate(self.lamps.is_some());
                self.local_shadows=Some((State::new(config),&HOOKS));
            }
            pub fn local_shadow_work(&self)->LocalShadowWork{
                let s=self.local_shadows.as_ref();
                let q=k::g3_atlas_work(s.is_some(),s.map_or_else(Default::default,|(s,_)|s.work)).unwrap();
                LocalShadowWork{tiles_allocated:q.tiles_allocated,dropped_shadowed_lights:q.dropped_shadowed_lights}
            }
            #[cfg(debug_assertions)]
            pub fn local_shadow_seed(&mut self,seed:LocalShadowFault){
                let tag=k::g3_atlas_seed(self.local_shadows.is_some(),seed as u32).unwrap().tag;
                assert_ne!(tag,0,"enable local_shadows");
                self.local_shadows.as_mut().unwrap().0.seed=tag;
            }
        }
    };
}
local_shadows_impl!((););
local_shadows_impl!(M; <M: crate::producer::models::Moving>);
