"""Translate typed handles and issue the layout decisions in pipeline_state."""
from pathlib import Path

def splice(s,start,end,body):
    i=s.index(start)
    return s[:i]+body+s[s.index(end,i):]

def gpu(s):
    s=splice(s,'type PendingPipeline =',';','type PendingPipeline = crate::rc_native::RcLazy')
    s=s.replace('Vec<Vec<Option<PendingPipeline>>>','Vec<Vec<PendingPipeline>>')
    s=s.replace('lazy_left: usize,','deferred: crate::rc_native::RcLazyTable,')
    s=s.replace('lazy_left: 0,','deferred: Default::default(),')
    return s.replace('    #[cfg(debug_assertions)]\n    lazy_visits: u64,','').replace(
        '            #[cfg(debug_assertions)]\n            lazy_visits: 0,','')

def install(s):
    s=s.replace('if *anisotropy > 1 {','''let flags=k::rc_pipe_sampler(*anisotropy as u32,desc.compare.is_some()).unwrap();
            if flags&1!=0 {''')
    s=splice(s,'            let kind = match desc.compare','            bind_fragment(&mut entries, binding, kind);','''            let kind=if flags&2!=0{BindingKind::ComparisonSampler}else{BindingKind::Sampler};
''')
    s=splice(s,'                let elements = u64::from(registered.elements);','            });','''                let plan=k::rc_pipe_indices(m.stride() as u64,registered.elements).unwrap();
                let format=if plan>>63!=0{IndexFormat::Uint16}else{IndexFormat::Uint32};
                (handle,format,plan&0x7fff_ffff_ffff_ffff)
''')
    s=s.replace('            if !pipeline.samples.is_empty() {','''            let inputs_plan=k::rc_pipe_inputs(!pipeline.samples.is_empty(),MULTI,step.filter_binding.is_some(),input_sampler.is_some()).unwrap();
            if inputs_plan&1!=0 {''')
    s=splice(s,'                if MULTI {\n                    if let Some(binding) = step.filter_binding','                w.push(Command::CreateBindGroupLayout(inputs, sample_entries));','''                if inputs_plan&4!=0{
                    let sampler=self.handle();
                    w.push(Command::CreateSampler(sampler,SamplerDesc{
                        address:AddressMode::ClampToEdge,mag:Filter::Linear,min:Filter::Linear,
                        mipmap:Filter::Nearest,compare:None,
                    }));
                    input_sampler=Some(sampler);
                }
                if inputs_plan&2!=0{
                    bind_fragment(&mut sample_entries,step.filter_binding.unwrap(),BindingKind::Sampler);
                }
''')
    s=splice(s,'                row.resize(id + 1, None);','            } else {\n                let samples =','''                if id>=row.len(){row.resize(id+1,PendingPipeline::default());}
                let pack=|a:u32,b:u32|u64::from(a)|(u64::from(b)<<32);
                assert!(k::rc_lazy_register(&mut self.deferred,row,id.try_into().unwrap(),
                    pack(groups.0.index,groups.0.generation),pack(shader.index,shader.generation),step.color_only).unwrap());
''')
    s=splice(s,'        if !without_depth && samples ==','            let shader = self.shader(','''        let index=k::rc_pipe_select(samples==SampleCount::One,without_depth,
            samples==self.pipeline_samples(&slot.registered,pipeline)).unwrap();
        if index==4{self.ensure_pipeline(w,i,p,slot);return}
        let selection=index as usize;
        let pipe=self.made[i].pipelines[p as usize];
        let prior=self.variant(i);
        let table=prior.and_then(|v|v.tables[selection].as_ref());
        let alternate=table.is_some_and(|t|t[p as usize].handle!=pipe.handle);
        let action=k::rc_pipe_variant(prior.is_some(),table.is_some(),alternate,pipe.inputs.is_some(),
            without_depth,MULTI,false).unwrap();
        if action==0{return}
        let core=self.base.as_ref().expect("prepared").layout;
        let own=self.made[i].layout;
        if action&1!=0{
''')
    s=splice(s,'        let layout = match pipe.inputs','        let desc = self.describe(w, pipeline, layout, shader, color_only, samples);','''        let layout=if action&4!=0{
            let layout=self.handle();
            w.push(Command::CreatePipelineLayout(layout,vec![core,own,pipe.inputs.unwrap()]));
            layout
        }else{plain};
        // Resolve producer colour policy after creating the layout, as on the original path.
        let color_only=if MULTI && !without_depth {
            let colour=crate::StepPipelines::get(slot.producer.step_pipelines(),p).color_only;
            k::rc_pipe_variant(true,true,false,pipe.inputs.is_some(),false,true,colour).unwrap()&8!=0
        }else{action&8!=0};
''')
    s=splice(s,'        let table = slots[i].as_mut()', '        table[p as usize].handle = handle;', '''        let selected=&mut slots[i].as_mut().expect("made above").tables[selection];
        if action&2!=0{*selected=Some(pipelines.clone());}
        let table=selected.as_mut().unwrap();
''')
    s=splice(s,'        let targets = match pipeline.role','        // Depth is reversed:', '''        let flags=k::rc_pipe_layout(pipeline.procedural,pipeline.role==Role::DepthOnly,pipeline.linear,
            color_only,self.fault(RenderFault::DepthUntested)).unwrap();
        let targets=match flags&6{
            0=>Vec::new(),
            val=>vec![ColorTarget{format:if val==4{LINEAR_FORMAT}else{self.target_format},blend,write_mask:15}],
        };
''')
    s=splice(s,'            compare: match self.fault(RenderFault::DepthUntested)', '            stencil:', '''            compare:if flags&16!=0{Compare::Always}else{Compare::GreaterEqual},
''')
    s=s.replace('let (mut attributes, mut offset) = (Vec::new(), 0);','let (mut attributes, mut offset) = (Vec::new(), 0u64);')
    s=s.replace('                offset,','                offset:k::rc_pipe_attribute(std::slice::from_mut(&mut offset),bytes_of(*format)).unwrap(),')
    s=s.replace('            offset += bytes_of(*format);','')
    s=s.replace('let vertices = if pipeline.procedural {','let vertices = if flags&1==0 {')
    s=s.replace('depth: (!color_only).then_some(depth)','depth: (flags&8!=0).then_some(depth)')
    s=splice(s,'    pub fn ensure_pipeline(', 'impl crate::Renderer {',Path(__file__).with_name('lazy.rs').read_text()+'\n')
    s=splice(s,'            if slot.registered.name != producer {','                for (p, pending) in row.iter().enumerate() {','''            let mut passes=k::rc_hint_order(slot.registered.name.as_bytes(),producer.as_bytes(),row.len().try_into().unwrap()).unwrap();
            while passes!=0 {
                let priority=match passes&15{1=>true,2=>false,_=>unreachable!()};
                passes>>=4;
''')
    s=splice(s,'                    if let Some(pending) = pending {','                }\n            }\n        }\n        Frame {','''                    if k::rc_lazy_hint(pending,first.as_bytes(),slot.registered.pipelines[p].vertex.as_bytes(),priority).unwrap(){
                        self.gpu.write_pipeline(&mut w,i,p,slot,*pending);
                    }
''')
    return s.replace('self.gpu.lazy_visits','self.gpu.deferred.visits').replace('variant_index, Blend','Blend')
