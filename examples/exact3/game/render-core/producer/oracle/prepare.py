from pathlib import Path
"""Replace decision bodies in the disposable overlay. Keep GPU sinks and trait dispatch."""
def splice(s,a,b,v):
    i=s.index(a)
    return s[:i]+v+s[s.index(b,i):]

def pipeline(s):
    s=s.replace('2 * usize::from(without_depth) + usize::from(samples != exact_gpu_device::SampleCount::One)',
                'k::rc_variant_index(samples as u32,without_depth).unwrap() as usize')
    s=splice(s,'        match (self.cull_back','    /// Draws colour through','''        match k::rc_cull_mode(self.cull_back,self.cull_front).unwrap(){
            0=>Cull::None,1=>Cull::Front,2=>Cull::Back,_=>unreachable!()
        }
    }

''')
    s=s.replace('self.depth_write && !(self.role == Role::DepthOnly && dry_depth_pass)',
                'k::rc_writes_depth(self.depth_write,self.role==Role::DepthOnly,dry_depth_pass).unwrap()')
    s=splice(s,'        let size = self.size.map','impl Registered {','''        let mut size=[0;2];
        let offset=k::rc_mip_offset(self.size[0],self.size[1],level,self.format as u32,&mut size).unwrap();
        assert_ne!(offset,u64::MAX);
        (size,offset as usize)
    }
}

''')
    return splice(s,'        if pass.post.is_some()','\n    }','''        k::rc_producer_draws(pass.post.is_some(),self.post.is_some(),all,self.passes.is_empty(),
            self.passes.contains(&pass.name),self.pipelines.iter().any(|p|p.role==pass.role)).unwrap()''')

def registrar(s):
    s=splice(s,'        if self.registered.record {','        #[cfg(target_arch = "wasm32")]','''        {
            let n=k::rc_part_words(self.registered.record,kind,values,&mut []).unwrap() as usize;
            if n!=0 {
                let words=self.registered.selection.get_or_insert_with(Vec::new);
                let at=words.len();
                words.resize(at+n,0);
                assert_eq!(k::rc_part_words(true,kind,values,&mut words[at..]).unwrap(),n as u64);
            }
        }
''')
    s=splice(s,'        let max_levels =','        let count = levels.len()', '''        let mut sizes=[0;32];
        if levels.len()>sizes.len(){refuse();}
        for (to,from) in sizes.iter_mut().zip(&levels){*to=from.len() as u64;}
        let total=k::rc_mip_texture(size[0],size[1],&sizes[..levels.len()],isize::MAX as u64).unwrap() as usize;
        if total==0{refuse();}
''')
    s=splice(s,'        let (bw, bh) = format.block_size();','            crate::refusal::layer_array(name','''        if !k::rc_register_array(size[0],size[1],layers,format as u32,levels,MIPS).unwrap(){
''')
    return s.replace('pipeline.role == Role::Color && pipeline.fragment.is_none()',
        '!k::rc_pipeline_stage(pipeline.role==Role::Color,pipeline.fragment.is_some()).unwrap()').replace(
        'pipeline.role == Role::Color\n            && pipeline.linear != matches!(target, crate::PassTarget::Linear(..))',
        '!k::rc_pipeline_target(pipeline.role==Role::Color,pipeline.linear,matches!(target, crate::PassTarget::Linear(..))).unwrap()')

def time(s):
    return '''use crate::Registrar;
#[cfg(not(exact_baked_shaders))]
pub(crate) fn splice_time(source: &mut String) {
    let mut out=vec![0;source.len()+17];
    let n=k::rc_splice_time(source.as_bytes(),&mut out).unwrap() as usize;
    out.truncate(n);
    *source=String::from_utf8(out).unwrap();
}
impl Registrar<'_> {
    pub fn displayed_tick(&mut self) {
        assert!(k::rc_registration_set(&mut self.registered.header,0,true).unwrap());
    }
}
'''

def adding(s):
    s=s.replace("(&'a mut Renderer);","(&'a mut Renderer,k::RcAdding);")
    s=s.replace('Adding(renderer)','''let lease=k::rc_adding_new(renderer.slots.len() as u32,renderer.identity).unwrap();
        Adding(renderer,lease)''')
    s=s.replace('self.0.add(producer);','''let boxed=producer.into_boxed();
        let slot=k::rc_adding_add(self.1,self.0.identity,self.0.slots.len() as u64,
            self.0.lifetime.is_some()).unwrap();
        if slot>u32::MAX as u64 {crate::refusal::producer_after_sync();}
        #[cfg(not(target_arch="wasm32"))]
        if let Err(refusal)=self.0.add_at(boxed,slot){panic!("{refusal}");}
        #[cfg(target_arch="wasm32")]
        self.0.add_at(boxed,slot);
        self.1=k::rc_adding_new(self.0.slots.len() as u32,self.0.identity).unwrap();''')
    return s.replace('self.0.capabilities()', '''exact_gpu_device::Capabilities(u32::try_from(
            k::rc_adding_capabilities(self.1,self.0.identity,self.0.capabilities().0).unwrap()).unwrap())''')

def renderer(s):
    return s.replace("fn add_boxed(&mut self, mut producer:", "fn add_boxed(&mut self, producer:").replace('''if self.lifetime.is_some() {
            crate::refusal::producer_after_sync();
        }''','''let lease=k::rc_adding_new(self.slots.len() as u32,self.identity).unwrap();
        let owner=k::rc_adding_add(lease,self.identity,self.producer_of.next() as u64,self.lifetime.is_some()).unwrap();
        self.add_at(producer,owner)
    }
    pub(crate) fn add_at(&mut self,mut producer: Box<dyn Producer>,owner:u64)->crate::keyed::Added {
        if owner>u32::MAX as u64 {crate::refusal::producer_after_sync();}''').replace(
        'owner: self.slots.len() as u32,','owner: owner as u32,')

def rows(s):
    s=s.replace("pub by: Vec<Vec<LookRow<'a>>>,","pub by: Vec<LookRow<'a>>,\n    pub spans: Vec<k::RcSpan>,")
    s=s.replace('(self.key(), matches!(self, LookRow::Known(..)))','(self.key(), k::rc_look_row(matches!(self, LookRow::Known(..)),false).unwrap()==1)')
    s=splice(s,'        match *self {\n            LookRow::Changed(c) if','\n    }','''        match (k::rc_look_row(matches!(self,Self::Known(..)),cfg!(debug_assertions)&&search).unwrap(),*self){
            (4,Self::Changed(c))=>Some(looks.row(c.owner())?.0),
            (2,Self::Changed(c))=>Some(c.value::<L>()?.0),
            (1,Self::Known(..))=>None,
            _=>unreachable!()
        }''')
    return s[:s.index("impl<'a> Rows<'a>")] + (Path(__file__).parent/'adapter/rows.rs').read_text()

def route_consumers(src):
    for name, before, after in [
            ('world', '        if over {\n            for rows in &mut rows.by',
             '        let mut rows=rows.finish();\n        if over {\n            for rows in &mut rows.by'),
            ('sync', '            rows,\n            false,', '            rows.finish(),\n            false,')]:
        path=src/'renderer'/(name+'.rs')
        text=path.read_text()
        assert text.count(before)==1, name
        path.write_text(text.replace(before,after))

def sync(s):
    import runpy
    s=runpy.run_path(str(Path(__file__).parent/"adapter/changes.py"))["install"](s)
    s=splice(s,'            Owner::Entity(e)\n                if !self.stale_owner','                #[cfg(debug_assertions)]','''            Owner::Entity(e) => {
                let alive=!self.stale_owner && self.world.is_some_and(|world|world.alive(*e));
                if k::rc_pose_source(true,alive,self.stale_owner,false,false,false).unwrap()==0{return Pose::IDENTITY;}
''')
    s=s.replace('if self.cached || self.state.used(e.index) {','if k::rc_pose_source(true,alive,self.stale_owner,self.cached,!self.cached && self.state.used(e.index),false).unwrap()==1 {')
    s=s.replace('.filter(|_| !self.gone)', '.filter(|_| k::rc_pose_source(false,false,false,false,false,self.gone).unwrap()==3)')
    s=s.replace('bytes.len() != self.payload || self.payload == 0','!k::rc_sized(self.payload as u64,bytes.len() as u64).unwrap()')
    s=splice(s,'    /// Refuses a token from','    /// Counts references','')
    for name,reason in [('payload','payload'),('range','poses')]:
        s=splice(s,'        self.renderer('+name+'.renderer);','        let named =',f'''        match k::rc_token_owner(self.renderer,{name}.renderer,self.owner,{name}.owner,self.faults[3]).unwrap(){{
            0=>(),1=>crate::refusal::foreign_renderer(),2=>crate::refusal::foreign_{reason}(),3=>return 0,_=>unreachable!()
        }}
''')
    for name in ('range','run'):
        s=s.replace('if at >= '+name+'.len {','if !k::rc_run_offset(at,'+name+'.len).unwrap() {')
    s=s.replace('u16::try_from(part).is_err()','!k::rc_draw_part(part).unwrap()')
    s=splice(s,'        if let Some(clips) = self.store.clips','        let key = (self.scope','''        if let (Some(clips),Some(id))=(self.store.clips.as_deref(),draw.clip_id){
            clips.validate(id,self.producer,self.owner,self.renderer);
        }
        match k::rc_draw_check(self.store.clips.is_some(),draw.clip_id.is_some(),draw.clip_id.map_or(0,|id|u32::from(id.slot)),
            draw.clip,draw.sort,draw.ordered_by_pose,self.store.has_pose_order).unwrap(){
            0=>(),1=>crate::refusal::clip_invalid(self.producer),2=>crate::refusal::clip_unsupported(self.producer),
            3=>crate::refusal::sort_max(self.producer),4=>crate::refusal::pose_rule(),_=>unreachable!()
        }
        if self.faults[0]{draw.sort=0;}
''')
    s=splice(s,'        self.renderer(geometry.2);','        let registered =','''        match k::rc_token_owner(self.renderer,geometry.2,self.owner,geometry.1,self.faults[3]).unwrap(){
            0|3=>(),1=>crate::refusal::foreign_renderer(),2=>crate::refusal::foreign_geometry(),_=>unreachable!()
        }
''')
    return splice(s,'        let count = (bytes.len() / stride)','        self.counters.bytes_uploaded += vertices','''        let count=k::rc_vertices_range(bytes.len() as u64,stride as u64,first,vertices.len()).unwrap();
        let Ok(count)=u32::try_from(count) else{
            crate::refusal::vertices_range(self.producer,bytes.len(),first,vertices.len());
        };
''')

def install(src):
    route_consumers(src)
    for file,adapt in [('time',time),('adding',adding),('rows',rows),('producer',pipeline),
                       ('producer/registrar',registrar),('producer/sync',sync),('renderer',renderer)]:
        path=src/(file+'.rs')
        path.write_text(adapt(path.read_text())+'\nuse crate::rc_native as k;\n')

    mesh=src.parents[1]/'mesh/src/lib.rs'
    body=splice(mesh.read_text(),'        let limited = self.models.len() >= 65_536;', '        let id = self.models.len() as u32;', '''        let mut args=[0u64;2];
        #[cfg(debug_assertions)]
        let faults=if self.faults[MeshFault::ModelLimitIgnored as usize]{16}else{0};
        #[cfg(not(debug_assertions))]
        let faults=0;
        if rc_native::gmsh_limit(self.models.len() as u32,faults,&mut args).unwrap()!=0{
            refusal::model_limit(args[0] as usize,args[1] as usize);
        }
''')
    mesh.write_text(body+'\n'+(src/'lib.rs').read_text().splitlines()[-1]+'\n')
