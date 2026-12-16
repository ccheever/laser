"""Replace the builder while preserving the externally editable Rust fields."""
from pathlib import Path

def replace(s,a,b,body):
    start=s.index(a)
    return s[:start]+body+s[s.index(b,start):]

def file(name):
    return Path(__file__).with_name(name+'.rs').read_text()

def install(src):
    path=src/'producer.rs'
    s=replace(path.read_text(),'pub struct StepPipelines(', '/// Something that draws looks',file('steps')+'\n')
    s=replace(s,'impl Pipeline {','    pub fn procedural(',file('builder'))
    for tag,field in enumerate(['procedural','back_to_front','lazy','linear']):
        s=s.replace(f'self.{field} = true;', f'self.{field}=self.option({tag},0).{field}!=0;')
    s=s.replace('self.fragment = Some(entry.into());',
        'let name=entry.into(); self.fragment=(self.option(4,0).has_fragment!=0).then_some(name);')
    s=s.replace('self.blend = blend;', 'self.blend=Self::blend_tag(self.option(5,blend as u32).blend);')
    s=s.replace('self.depth_write = write;', 'self.depth_write=self.option(6,write as u32).depth_write!=0;')
    s=s.replace('self.bias = (constant, slope.to_bits());','''let mut p=self.descriptor(0);
        assert!(k::rc_pipeline_bias(&mut p,constant,slope.to_bits()).unwrap());
        self.bias=(p.bias_constant,p.bias_slope);''')
    for back,front in [('true','false'),('false','true')]:
        s=s.replace(f'self.cull_back = {back};\n        self.cull_front = {front};',f'''let mut p=self.descriptor(0);
        assert!(k::rc_pipeline_faces(&mut p,{front}).unwrap());
        self.cull_back=p.cull_back!=0;
        self.cull_front=p.cull_front!=0;''')
    s=s.replace('self.samples.push((binding, texture, kind));','''let mut p=self.descriptor(0);
        // A single editable tail row. Existing samples remain public and mutable.
        let mut rows=[k::RcSample::default()];
        let row=k::RcSample {binding,texture:p.sample_count,kind:kind as u32};
        p.sample_count=0;
        assert!(k::rc_pipeline_sample(&mut p,&mut rows,row).unwrap());
        let row=rows[p.sample_count as usize-1];
        self.samples.push((row.binding, texture, match row.kind {
            0=>Sampled::Color,1=>Sampled::Depth,_=>unreachable!()
        }));''')
    s=s.replace('pub pipelines: Vec<Pipeline>,','''pub pipelines: Vec<Pipeline>,
    pub book: k::RcPipelineBook,
    pub descriptors: Vec<k::RcPipeline>,
    pub hooks: k::RcPassHooks,''')
    s=s.replace('self.pipelines.iter().any(|p|p.role==pass.role)',
                'k::rc_producer_role(&self.descriptors,pass.role as u32).unwrap()')
    path.write_text(s)
    path=src/'renderer.rs'
    s=path.read_text()
    start='        producer.register(&mut Registrar {'
    assert s.count(start)==1
    path.write_text(s.replace(start,'''        registered.book=crate::rc_native::rc_pipeline_book(registered.header.owner,registered.header.renderer).unwrap();
        registered.hooks=crate::rc_native::rc_pass_hooks().unwrap();
'''+start))
    path=src/'producer/registrar.rs'
    s=replace(path.read_text(),'        self.registered.pipelines.push(pipeline);','    /// Registers a pipeline for a declared target',file('admit')+'\n')
    s=replace(s,'        if MIPS || self.registered.layers.is_none()', '        self.registered.arrays.push', '''        self.registered.layers=Some(match k::rc_layer_install(&mut self.registered.hooks,MIPS).unwrap(){
            1=>&crate::layers::LAYERS, 2=>&crate::layers::MIPS, _=>unreachable!()
        });
''')
    for name,lit in [('HOOKS','false'),('LIT','true')]:
        s=s.replace(f'self.registered.post = Some(&crate::post::{name});',
                    f'let tag=k::rc_post_install(&mut self.registered.hooks,{lit},false).unwrap(); self.use_post(tag);')
    path.write_text(s)
