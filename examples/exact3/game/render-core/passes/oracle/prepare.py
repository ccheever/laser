"""Borrow packed ranges and camera words at the host command boundary."""
from pathlib import Path
import shutil

adapter=Path(__file__).with_name('adapter')

def splice(s,start,end,body):
    i=s.index(start)
    return s[:i]+body+s[s.index(end,i):]

def batch(s):
    s=splice(s,'impl PartialEq for Batch','pub(crate) type TargetFilter',(adapter/'batch.rs').read_text())
    s=splice(s,'        *self.draws += spans.len() as u64;', '    }\n}',(adapter/'draw.rs').read_text())
    s=s.replace('self.pass.reads.contains(&name)', 'self.pass.reads.iter().any(|s|k::rc_pass_reads(s.as_bytes(),name.as_bytes()).unwrap())')
    s=s.replace('!self.pass.reads.contains(texture)', '!self.reads(texture)')
    s=splice(s,'        if phased && self.deferred','\n    }','''        let mut packed=[0;64];
        let mut draws=0;
        for chunk in self.spans.chunks(32){
            for (dst,&(x,y)) in packed.chunks_exact_mut(2).zip(chunk){
                dst.copy_from_slice(&[x,y]);
            }
            draws+=k::rc_batch_draws(phased,self.deferred,&packed[..2*chunk.len()]).unwrap();
        }
        draws''')
    s=splice(s,'        if !self.unchecked && batch.geometry.2','        if let Some(filter) = self.filter', '''        let id=k::RcGeometryId {index:batch.geometry.0,owner:batch.geometry.1,renderer:batch.geometry.2};
        match k::rc_batch_admit(self.registered.header,id,batch.pipeline.0,
            self.registered.pipelines.len() as u64,self.registered.geometry.len() as u64,self.unchecked).unwrap(){
            0=>(),1=>crate::refusal::batch_renderer(name,pass),2=>crate::refusal::batch_unregistered(name,pass),_=>unreachable!()
        }
        let geometry=&self.registered.geometry[batch.geometry.0 as usize];
''')
    s=s.replace('if pipeline.role != self.pass.role {','''let formats=|run:&[exact_gpu_device::VertexFormat]|run.iter().map(|&v|v as u32).collect::<Vec<_>>();
        let shape=k::rc_batch_formats(pipeline.role as u32,self.pass.role as u32,&formats(&pipeline.layout),&formats(&geometry.layout)).unwrap();
        if shape==1 {''').replace('if pipeline.layout != geometry.layout {','if shape==2 {')
    s=s.replace('let (first, count) = batch.range.unwrap_or((0, elements));','''let bounds=k::rc_batch_bounds(&batch.row(),elements).unwrap();
        let (first,count)=((bounds>>32) as u32,bounds as u32);''')
    s=splice(s,'        let end = first.checked_add(count);','            true => geometry.reach','''        let extent=k::rc_batch_extent(first,count,elements).unwrap();
        let (lowest,highest)=match extent==2{
''')
    return s.replace('!(inside && lowest as i64 + base >= 0 && (highest as i64 + base) < vertices)',
                     '!k::rc_batch_validate(k::RcReach{first,count,low:lowest,high:highest},elements,batch.base_vertex as u32,vertices as u32).unwrap()')

def pixel(s):
    s=s.replace('pipelines: Vec<(ClearKey, Handle<RenderPipeline>)>,','keys: Vec<k::RcClearKey>,\n    pipelines: Vec<Handle<RenderPipeline>>,')
    s=s.replace('            pipelines: Vec::new(),','            keys: Vec::new(),\n            pipelines: Vec::new(),')
    s=s.replace('        clear.pipelines.push((key, pipeline));','')
    s=splice(s,'        let pipeline = self\n            .clear','            let uniform = gpu.buffer', (adapter/'clear.rs').read_text())
    s=splice(s,'            if changed && !asleep {','        } else {','''            seat.epoch = k::rc_pixel_epoch(seat.epoch,changed,asleep).unwrap();
''')
    s=splice(s,'        let Some((binding, bytes, _)) = self.uniform.filter','        entries.push(BindingLayout', '''        if k::rc_pixel_uniform(self.uniform.is_some(),producer==self.producer,self.uniform_buffer.is_some()).unwrap()&1==0 { return; }
        let (binding,bytes,_) = self.uniform.unwrap();
''')
    s=splice(s,'        let (Some((binding, bytes, _)), Some(buffer))','        entries.push(whole', '''        if k::rc_pixel_uniform(self.uniform.is_some(),producer==self.producer,self.uniform_buffer.is_some()).unwrap()&2==0 { return; }
        let (binding,bytes,_) = self.uniform.unwrap();
        let buffer=self.uniform_buffer.unwrap();
''')
    s=s.replace('if let (Some((_, size, write)), Some(buffer)) = (self.uniform, self.uniform_buffer) {','''if k::rc_pixel_uniform(self.uniform.is_some(),true,self.uniform_buffer.is_some()).unwrap()&4!=0 {
            let (_,size,write)=self.uniform.unwrap();
            let buffer=self.uniform_buffer.unwrap();''')
    s=splice(s,'    fn check_extent(self,','\n}', '''    fn grid(self,[width,height]:[u32;2])->Result<[u32;4],Fragment>{
        let [cols,rows]=self.virtual_size;
        let mut rect=[0;4];
        match k::rc_pixel_grid(cols,rows,width,height,self.integer_scale,&mut rect).unwrap(){
            0=>Ok(rect),272=>Err(crate::refusal::pixel_fit(cols,rows,width,height)),
            _=>unreachable!()
        }
    }
    fn check_extent(self,extent:[u32;2])->Result<(),Fragment>{self.grid(extent).map(|_|())}
    pub(crate) fn viewport(self,extent:[u32;2])->[u32;4]{
        self.grid(extent).unwrap_or_else(|e|crate::refusal::raise_pixel_fit(e))
    }''')
    s=splice(s,'    if matches!(pass.camera, crate::PassCamera::Screen)', '#[derive(Eq)]','''    k::rc_pixel_scene(matches!(pass.camera,crate::PassCamera::Screen),matches!(pass.name,"post.scene"|"post.depth"),
        pass.post.is_some(),pass.role==Role::Color,matches!(pass.target,crate::frame::PassTarget::View)).unwrap()
}

fn pixel_raster(passes:&[ScheduledPass],n:usize,view_matrix:&[f32;16])->bool{
    let pass=&passes[n];
    let depth=pass.depth_from.unwrap_or(pass.target);
    for (i,p) in passes[n..].iter().enumerate(){
        let scene=pixel_scene(p);
        let same=i!=0 && scene && p.camera.resolve(view_matrix,view_matrix)==pass.camera.resolve(view_matrix,view_matrix);
        let action=k::rc_pixel_raster(i==0,p.tile.is_some(),matches!(p.camera,crate::PassCamera::Screen),
            scene,p.color_only,p.clear_depth,p.depth_from.unwrap_or(p.target)==depth,same).unwrap();
        match action{0=>return false,1=>return true,2=>(),_=>unreachable!()}
    }
    false
}

''')
    s=splice(s,'#[derive(Eq)]\nstruct PixelKey', 'impl Renderer {',(adapter/'pixel.rs').read_text())
    s=splice(s,'use std::collections::HashMap;', '#[cfg(debug_assertions)]','')
    s=s.replace('HashMap<PixelKey, PixelView>','Grids').replace('HashMap::new()', 'Grids::default()')
    s=splice(s,'        if virtual_size.contains(&0)', '\n    }', '''        self.views.change(view, k::RcPixelView {
            width:virtual_size[0], height:virtual_size[1],
            integer_scale:k::rc_pixel_option(integer_scale,self.allow_integer_scale).unwrap() as u8,
            snapping:k::rc_pixel_option(snapping,self.allow_snapping).unwrap() as u8,
            bars:u32::from_le_bytes(bars),
        }, false, extent.unwrap_or_default())''')
    s=splice(s,'        let key = PixelKey {','\n    }','''        let hit=k::rc_pixel_lookup(&self.views.keys,view.0).unwrap();
        #[cfg(debug_assertions)]
        self.comparisons.set(self.comparisons.get()+(hit>>32) as usize);
        let at=hit as u32 as usize;
        assert_eq!(self.views.keys.get(at),Some(&(1u64<<32|u64::from(view.0))),"a pixel view has a grid");
        let row=self.views.rows[at];
        PixelView{virtual_size:[row.width,row.height],integer_scale:row.integer_scale!=0,bars:row.bars.to_le_bytes(),snapping:row.snapping!=0}''')
    s=s.replace('self.views.remove(&PixelKey::new(view));','self.views.change(view, Default::default(), true, [0,0]);')
    s=splice(s,'        for (at, value) in colour.into_iter()', '        w.write(uniform', '''        assert!(k::rc_pixel_clear(&colour.map(f32::to_bits),&mut bytes).unwrap());
''')
    s=splice(s,'        if !pixel_scene(pass) || pass.role', '\n    }', '''        let earlier=passes[..n].iter().any(|p| p.target==pass.target && p.role==Role::Color && p.clear_color.is_some() && pixel_scene(p));
        let mut bars=[0;4];
        match k::rc_pixel_bars(pixel_scene(pass),pass.role==Role::Color,pass.clear_color.is_some(),earlier,u32::from_le_bytes(pixel.bars),&mut bars).unwrap(){
            0=>(),1=>*clear=None,2=>*clear=Some(bars.map(f32::from_bits)),_=>unreachable!()
        }''')
    s=s.replace('w.push(', 'pixel_push(w, ').replace('w.arena(', 'pixel_arena(w, ').replace('w.write(', 'pixel_write(w, ')
    return s+'\n'+(adapter/'stream.rs').read_text()

def post(s):
    s=s.replace('            renderer.slots[post]','''            let headers:Vec<_>=renderer.slots.iter().map(|s|s.registered.header).collect();
            assert!(k::rc_phase_fit(&headers,renderer.identity,post.try_into().unwrap()).unwrap());
            renderer.slots[post]''')
    s=s.replace('    mut id: u32,','    id: u32,')
    s=splice(s,'    if let Some((_, linear)) = registered','\n}', '''    let pairs:Vec<_>=registered.variants.iter().map(|&(a,b)|(u64::from(a)<<32)|u64::from(b)).collect();
    let linear=matches!(pass.target,crate::PassTarget::Linear(..));
    let chosen=k::rc_post_pick(&pairs,id,pass.encoded_only,linear).unwrap();
    let id=u32::try_from(chosen).ok()?;
    let pipe=registered.pipelines.get(id as usize)?;
    k::rc_pipeline_target(pipe.role!=crate::Role::DepthOnly,pipe.linear,linear).unwrap().then_some(id)''')
    s=splice(s,'        if change.change() == Change::Removed','            continue;', '''        if !k::rc_post_inspect(change.change()==Change::Removed,change.owner().ordered_ordinal("exact.post").is_some(),
            renderer.producer_of.contains_key(change.look())).unwrap(){
''')
    s=splice(s,'            if entry.owner() == change.owner()', '        }\n        if present', '''            present=k::rc_post_present(present,entry.owner()==change.owner(),entry.look()==change.look(),entry.change()==Change::Removed).unwrap();
''')
    s=s.replace('if !(0.0..=1.0).contains(&phase) {','if !k::rc_post_phase(phase.to_bits()).unwrap() {')
    s=splice(s,'    let had_post =', '    if let Some(schedule)', '''    let headers: Vec<_> = renderer.slots.iter().map(|s|s.registered.header).collect();
    let lit=renderer.post.unwrap().1.filter.is_some();
    let hooks=k::rc_post_bind(&headers,renderer.identity,post.try_into().unwrap(),lit,MULTI).unwrap();
    assert_ne!(hooks.post,0);
''')
    s=splice(s,'        let has_named =', '        seat.schedule = schedule;', (adapter/'post.rs').read_text())
    return splice(s,'    if (renderer.fault(RenderFault::PostSweepEveryFrame)', '        renderer.gpu.release_named(writer, id.0);','''    let sweep=renderer.fault(RenderFault::PostSweepEveryFrame);
    let targets=renderer.fault(RenderFault::PostTargetsEveryFrame);
    if k::rc_post_sweep(sweep,sweep && passes==SCHEDULE,targets,targets && passes.iter().any(|p|p.post.is_some())).unwrap(){
''')

def phases(s):
    s=s.replace('    let slot = r.depth?;',"""    let slot = r.depth?;
    let headers: Vec<_> = r.slots.iter().map(|s|s.registered.header).collect();
    assert!(k::rc_phase_fit(&headers,r.identity,slot.try_into().unwrap()).unwrap());""")
    start=s.index('        for plan in plans {',s.index('        let (view, pass, _, _, now) = at;'))
    end=s.index('        #[cfg(debug_assertions)]\n        {\n            self.work[4]',start)
    s=s[:start]+(adapter/'partition.rs').read_text()+s[end:]
    s=s.replace('use exact_game_core::math::Lerp;','')
    s=s.replace('    let any_tiled = non_tiled < count;', '')
    s=s.replace('if !any_tiled && non_tiled_fitted == 0 {','''let merge=k::rc_merge_depth(count as u32,non_tiled as u32,non_tiled_fitted as u32,!passes[scene].reads.is_empty()).unwrap();
    if merge==0 {''')
    s=s.replace('(non_tiled_fitted == 0 || non_tiled_fitted == non_tiled) && passes[scene].reads.is_empty(),','merge!=1,')
    s=splice(s,'    let mut merged = passes[..scene].to_vec();','    merged.push(passes[scene].reads(reads));',
             (adapter/'depth.rs').read_text())
    s=s.replace('use crate::poses::{Scope, ViewKey};','use crate::poses::ViewKey;')
    s=s.replace('use exact_game_core::{Sim, Tick, View};','use exact_game_core::{Sim, View};')
    s=splice(s,'type Deferred =','\n','type Deferred = k::RcDeferredKey;')
    s=s.replace('    moving: Option<(Tick, f32)>,','    moving: k::RcMotion,')
    s=s.replace('    high: Vec<u64>,','''    high: Vec<u64>,
    revisions: Vec<u64>,
    current: Vec<Deferred>,''')
    s=splice(s,'    let (plan, batch) =','}\n\nimpl Blended for Kept',(adapter/'deferred.rs').read_text())
    s=splice(s,'        let revision = |p:', '            #[cfg(debug_assertions)]\n            let walked', '''        self.revisions.clear();
        self.revisions.extend(r.slots.iter().map(|slot| slot.store.revision));
        let across = r.fault(RenderFault::BlendedKeptAcrossWrap);
        let force = r.fault(RenderFault::BlendedWrapEachFrame);
        if k::rc_order_wrap(&mut self.high, &self.revisions, false, across, force).unwrap() {
            let wrapped = |o: &Order| k::rc_order_expired(&self.high, &self.revisions, &o.batches).unwrap();
''')
    s=splice(s,'            for (p, high) in self.high', '        if !self.orders.contains_key', '''            k::rc_order_wrap(&mut self.high, &self.revisions, true, across, force).unwrap();
        }
''')
    s=splice(s,'                for d in &order.batches {','                let orders = self.orders.get_mut', '''                self.high.resize(r.slots.len(), 0);
                assert!(k::rc_order_keep(&mut self.high, &order.batches).unwrap());
''')
    s=splice(s,'        let now = self.deferred.iter()', '\n    }','''        self.current.clear();
        self.current.extend(self.deferred.iter().map(|&d| deferred(r, plans, d)));
        k::rc_order_matches(&matrix.map(f32::to_bits), &order.matrix.map(f32::to_bits),
            &order.moving, r.tick.0, phase.to_bits(), &order.batches, &self.current).unwrap()''')
    s=s.replace('moving: moving.then_some((r.tick, phase)),',
                'moving: k::RcMotion {active: moving as u8, tick:r.tick.0, phase:phase.to_bits()},')
    s=s.replace('        let (mut drawn, mut moving) = (Vec::new(), false);','''        let (mut drawn, mut moving) = (Vec::new(), false);
        let words=matrix.map(f32::to_bits);''')
    s=splice(s,'                exact_game_core::data::shared_sort_by_key_with(&mut drawn', '            }\n            #[cfg(debug_assertions)]', '''                let keys: Vec<_> = drawn.iter().map(|row|u64::from(row.0)).collect();
                let mut order=vec![0;drawn.len()];
                let mut work=vec![0;drawn.len()];
                assert!(k::rc_blend_order(&keys,&mut order,&mut work).unwrap());
                drawn=order.into_iter().map(|i|drawn[i as usize]).collect();
''')
    return splice(s,'                moving |= before.translation','                drawn.push((key', '''                let (a,z)=(before.translation,after.translation);
                let ends=[a.x,a.y,a.z,z.x,z.y,z.z].map(f32::to_bits);
                let pair=k::rc_blended_depth(&words,&ends,phase.to_bits()).unwrap();
                moving|=pair>>32!=0;
                let key=pair as u32;
''')

def install(src):
    shutil.copyfile(adapter/'lit.rs',src/'lit.rs')
    for name,adapt in [('phases',phases),('pixel',pixel),('batch',batch),('post',post)]:
        p=src/(name+'.rs')
        p.write_text(adapt(p.read_text()).replace('k::rc_','crate::rc_native::rc_').replace('k::Rc','crate::rc_native::Rc'))
