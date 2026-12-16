"""Keep resource and command handles in the Rust host. Run the state changes in K."""
def splice(s,start,end,body):
    i=s.index(start)
    return s[:i]+body+s[s.index(end,i):]

def gpu(s):
    from pathlib import Path
    s+='\n'+Path(__file__).with_name('resource_map.rs').read_text()
    s+='\n'+Path(__file__).with_name('name_rows.rs').read_text()
    s=s.replace("KeyMap<u32, OrderedMap<&'static str, Named>>",'ViewMap<NameRows>')
    s=s.replace('KeyMap<u32, KeyMap<u32, Inputs>>','ViewMap<ResourceIndex<Inputs>>')
    s=s.replace('type Inputs = (Handle<BindGroup>, Vec<Handle<TextureView>>);','type Inputs = (Handle<BindGroup>, Vec<u64>);')
    set_mode='gpu.zero_base.prepare = self.zero_base.prepare;'
    assert s.count(set_mode)==1
    s=s.replace(set_mode,'gpu.zero_base.set_enabled(self.zero_base.state.enabled != 0);')
    s=splice(s,'        let limit = (u32::MAX','\n    }','''        k::rc_gpu_fits(offset as u64,length as u64,isize::MAX as u64).unwrap()''')
    s=splice(s,'        let handle = Handle::new(self.next','\n    }','''        let h=k::rc_gpu_handle(std::slice::from_mut(&mut self.next),self.generation).unwrap();
        assert_ne!(h,u64::MAX);
        Handle::new(h as u32,(h>>32) as u32)''')
    s=s.replace('users: [usize; 2]','users: [u64; 2]')
    s=s.replace('        let at = usize::from(named);','').replace('row.users[at] += 1;', 'assert_eq!(k::rc_gpu_users(&mut row.users,named,true,false).unwrap(),1);')
    s=s.replace('users[at] = 1;', 'assert_eq!(k::rc_gpu_users(&mut users,named,true,false).unwrap(),1);')
    return splice(s,'        row.users[usize::from','        if let Some((texture, view)) = row.depth','''        let action=k::rc_gpu_users(&mut row.users,named.is_some(),false,shared).unwrap();
        assert_ne!(action,0);
        let unused=action==3;
        let release_depth=action>=2;
''')

def buffers(s):
    from pathlib import Path
    assert 'pub struct FrameData' in s and 'fn step(' in s
    return Path(__file__).with_name('buffers.rs').read_text()

def emit(s):
    s=s.replace('bound: (false, None, None),\n            bound_zero: false,','bound: [0;4],')
    s=s.replace('bound: (bool, Option<u32>, Option<u32>),\n    bound_zero: bool,','bound: [u32;4],')
    from pathlib import Path
    s=splice(s,'        let pipelines = variant','        Emit {','''        let table = variant.and_then(|t| self.variant(i)?.tables[t].as_deref());
        let pipelines = if k::rc_emit_variant(variant.is_some(), table.is_some()).unwrap() {
            table.unwrap()
        } else { &made.pipelines };
''')
    return s[:s.index("impl Emit<'_> {")]+Path(__file__).with_name('emission.rs').read_text()

def zero(s):
    from pathlib import Path
    assert 'type PrepareFn =' in s and 'pub(crate) fn prepare_zero_base(' in s
    return (Path(__file__).with_name('zero.rs')).read_text()

def zero_frame(s):
    return splice(s, '        if let Some(prepare) = self.gpu.zero_base.prepare {',
                  '        // Each texture a pass of this frame drew',
                  '        self.gpu.prepare_zero_base(&mut w, &self.slots, &planned, now);\n')

def named(s):
    s=splice(s,'        let needs_attachment =','        let (view, mut attachment)','''        let old=self.named_target(view_id,name);
        let (extent,f,attached)=old.map_or(([0;2],0,false),|x|(x.size,x.format as u32,x.attachment.is_some()));
        let plan=k::rc_named_plan(colour,needs_depth,old.is_some(),attached,size[0],size[1],format as u32,
            extent[0],extent[1],f).unwrap();
        let prior=old.filter(|_|plan&1!=0);
''')
    s=s.replace('if colour {\n                self.add_size','if plan&4!=0 {\n                self.add_size')
    s=s.replace('if needs_attachment && attachment.is_none()', 'if plan&2!=0')
    s=s.replace('(named.format == Format::Depth32Float) == (kind == Sampled::Depth)','k::rc_named_sample(named.format==Format::Depth32Float,kind==Sampled::Depth).unwrap()')
    s=s.replace('OrderedMap::new()', 'NameRows::default()')
    s=s.replace('groups.get(pipeline)', 'groups.get(u64::from(pipeline))')
    s=splice(s,'        let depth = if colour {','        (view, depth)', '''        let depth=match k::rc_named_depth(colour,needs_depth,attachment.is_some()).unwrap(){
            2=>Some(view),1=>Some(attachment.unwrap().1),_=>None,
        };
''')
    s=splice(s,'        if old.is_some_and','        let mut views =','''        if k::rc_sampling_reuse(samples.len() as u64,old.map_or(0,|v|v.1.len() as u64),old.is_some()).unwrap(){
            let held=&old.unwrap().1;
            if samples.iter().enumerate().all(|(at,&(_,texture,kind))|{
                let token=sample_token(resolve(texture,kind));
                k::rc_sampling_equal(held,at.try_into().unwrap(),token).unwrap()
            }){return}
        }
''')
    s=s.replace('views.push(view);','views.push(sample_token(view));')
    s=splice(s,'        if let Some((old, _))','        w.push(Command::CreateBindGroup','''        let filter=if MULTI{crate::StepPipelines::get(slot.producer.step_pipelines(),p).filter_binding}else{None};
        let action=k::rc_sampling_group(MULTI,filter.is_some(),old.is_some()).unwrap();
        if action&2!=0{w.destroy(Kind::BindGroup,old.unwrap().0);}
        let group=self.handle();
        let layout=self.made[i].pipelines[p as usize].inputs.expect("a sampling pipeline");
        if action&1!=0{
            entries.push(Binding{binding:filter.unwrap(),resource:BindingResource::Sampler(
                self.made[i].input_sampler.expect("registered input sampler"))});
        }
''')
    s=s.replace('rows.set(view, KeyMap::new());','rows.set(view,ResourceIndex::default());')
    s=s.replace('.insert(p, (group, views));','.put(u64::from(p),(group,views));')
    s=splice(s,'                groups.retain(', '        w.destroy(Kind::TextureView, old.view);','''                groups.retire_groups(w,&old);
                if groups.tree.len==0{rows.remove(owner);}
            }
        }
''')
    return splice(s,'        if let Some((texture, depth)) = old','            self.release_size(w, old.size, Some(owner));','''        let action=k::rc_named_drop(old.attachment.is_some(),self.fault(RenderFault::SharedDepth),old.format!=Format::Depth32Float).unwrap();
        if action&1!=0{
            let (texture,depth)=old.attachment.unwrap();
            w.destroy(Kind::TextureView,depth);
            w.destroy(Kind::Texture,texture);
        }
        if action&2!=0{
''')

def msaa(s):
    from pathlib import Path
    body=Path(__file__).with_name('multisample.rs').read_text()
    s=splice(s,'/// A multisampled attachment,','/// Releases what a view acquired','')
    s=s.replace('KeyMap<[u32; 2], Vec<Sampled>>','ResourceIndex<Bucket>')
    s=s.replace('KeyMap<u32, Vec<Acquired>>','ResourceIndex<Acquisitions>')
    s=s.replace('KeyMap::new()', 'ResourceIndex::default()')
    s=s.replace('Msaa::new(msaa.samples, msaa.ops)','Msaa::new(k::rc_sample_mode(msaa.mode.count).unwrap(),msaa.ops)')
    s=s.replace('samples: SampleCount,', 'mode: k::RcSampleMode,')
    s=s.replace('            samples,','            mode,')
    s=splice(s,'    /// Attachments and acquisitions examined,','\n}', '')
    s=s.replace('            #[cfg(debug_assertions)]\n            visits: 0,','')
    s=s.replace('self.msaa = (samples != SampleCount::One).then(|| Msaa::new(samples, &OPS));',
                'let mode=k::rc_sample_mode(match samples { SampleCount::One=>1, SampleCount::Four=>4, #[cfg(not(target_arch="wasm32"))] SampleCount::Two=>2 }).unwrap(); self.msaa=(mode.count!=0).then(||Msaa::new(mode,&OPS));')
    s=s.replace('|m| m.samples)', '|m| samples(&m.mode))').replace('|msaa| msaa.visits)', '|msaa| msaa.mode.visits)')
    return splice(s,'    fn holds(&self,','impl Gpu {','}\n'+body+'\n')

def pipelines(s):
    s=splice(s,'        if pipeline.role == Role::DepthOnly','            SampleCount::One','''        if k::rc_single_sample(pipeline.role==Role::DepthOnly,registered.name=="post",Self::NO_POST,
            self.has_lit_post,pipeline.linear).unwrap(){
''')
    s=s.replace('pipeline.lazy && !self.eager_pipelines','k::rc_pipeline_lazy(pipeline.lazy,self.eager_pipelines,1).unwrap()')
    s=s.replace('!pipeline.lazy || self.lazy_left == 0','!k::rc_pipeline_lazy(pipeline.lazy,false,self.lazy_left as u64).unwrap()')
    s=splice(s,'        let blend = match pipeline.blend','        let targets =','''        let blend=match k::rc_pipeline_blend(match pipeline.blend{Blend::Opaque=>0,Blend::Alpha=>1,Blend::Add=>2},
            self.fault(RenderFault::BlendIgnored),self.fault(RenderFault::AddAlphaChanges)).unwrap(){
            0=>None,
            1=>Some(BlendState{color:add(SrcAlpha,OneMinusSrcAlpha),alpha:add(One,OneMinusSrcAlpha)}),
            n@(2|3)=>Some(BlendState{color:add(SrcAlpha,One),alpha:add(if n==3{One}else{Zero},One)}),
            _=>unreachable!()
        };
''')
    return s

def install(src):
    for file,adapt in [('gpu',gpu),('gpu/emit',emit),('gpu/msaa',msaa),('gpu/named',named),
                       ('gpu/pipelines',pipelines),('buffers',buffers),('frame',zero_frame),('zero_base',zero)]:
        p=src/(file+'.rs')
        text=adapt(p.read_text())
        if file in ('gpu','gpu/pipelines'):
            from pathlib import Path
            import runpy
            adapter=runpy.run_path(str(Path(__file__).with_name('pipe_adapter.py')))
            text=adapter['gpu' if file=='gpu' else 'install'](text)
        if file=='gpu':
            text=runpy.run_path(str(Path(__file__).with_name('gpu_adapter.py')))['install'](text)
        if file in ('gpu','gpu/pipelines'):
            requests=runpy.run_path(str(Path(__file__).with_name('request_adapter.py')))
            text=requests['gpu' if file=='gpu' else 'pipelines'](text)
        if file=='gpu/named':
            text=text.replace('.and_then(|size| size.depth)', '.and_then(Attachments::loan)')
        p.write_text(text.replace('k::rc_','crate::rc_native::rc_'))
    # Both consumers now take K mip plans. Remove the obsolete helper
    # only in the overlay where the registrar has already been adapted.
    producer=src/'producer.rs'
    if 'super::next_mip(' not in (src/'producer/registrar.rs').read_text():
        helper='pub(crate) fn next_mip(size: [u32; 2]) -> [u32; 2] {\n    size.map(|side| (side / 2).max(1))\n}'
        assert producer.read_text().count(helper)==1
        producer.write_text(producer.read_text().replace(helper,''))
