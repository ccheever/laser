"""Keep resource and command handles in the Rust host. Run the state changes in K."""
def splice(s,start,end,body):
    i=s.index(start)
    return s[:i]+body+s[s.index(end,i):]

def gpu(s):
    from pathlib import Path
    s+='\n'+Path(__file__).with_name('resource_map.rs').read_text()
    set_mode='gpu.zero_base.prepare = self.zero_base.prepare;'
    assert s.count(set_mode)==1
    s=s.replace(set_mode,'gpu.zero_base.set_enabled(self.zero_base.state.enabled != 0);')
    s=splice(s,'        let limit = (u32::MAX','\n    }','''        k::rc_gpu_fits(offset as u64,length as u64,isize::MAX as u64).unwrap()''')
    s=splice(s,'        let handle = Handle::new(self.next','\n    }','''        let h=k::rc_gpu_handle(std::slice::from_mut(&mut self.next),self.generation).unwrap();
        assert_ne!(h,u64::MAX);
        Handle::new(h as u32,(h>>32) as u32)''')
    s=splice(s,'        if let Some(target) = known.filter','        let old = self.targets.remove','''        let size=known.map_or([0,0],|t|t.pixels);
        let plan=k::rc_gpu_target(known.is_some(),known.is_some_and(|t|t.texture==texture),
            size[0],size[1],pixels[0],pixels[1]).unwrap();
        if plan==0{return known.unwrap().view;}
''')
    s=s.replace('old.as_ref().is_none_or(|old| old.pixels != pixels)','plan==2')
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
    return splice(s,'                    let held = views.contains','                    if held {','''                    let held=k::rc_named_retire(views.contains(&old.view),old.attachment.is_some(),
                        old.attachment.is_some_and(|(_,depth)|views.contains(&depth))).unwrap();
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
        p.write_text(adapt(p.read_text()).replace('k::rc_','crate::rc_native::rc_'))
