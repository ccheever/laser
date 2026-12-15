"""Keep resource and command handles in the Rust host. Run the state changes in K."""
def splice(s,start,end,body):
    i=s.index(start)
    return s[:i]+body+s[s.index(end,i):]

def gpu(s):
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
    s=splice(s,'        let mut counts','        d.rows.push','''        let mut words=[0;30];
        if !k::rc_frame_declare(pack(&d.rows,&mut words),binding,bytes,stage_code(stage)).unwrap(){
            crate::refusal::frame_buffer();
        }
''')
    s=splice(s,'        let row = self.rows','        self.writer.write','''        let mut words=[0;30];
        let action=k::rc_frame_data_write(pack(self.rows,&mut words),binding,offset,bytes.len() as u64).unwrap();
        if action==0{crate::refusal::frame_write();}
        let n=action as usize-1;
''')
    return s+'''
fn stage_code(s:Stages)->u32{match s{Stages::Vertex=>1,Stages::Fragment=>2,_=>3}}
// At most three vertex-only and seven fragment-only declarations can be live.
fn pack<'a>(rows:&[(u32,u64,Stages)],words:&'a mut [u64;30])->&'a [u64]{
    for (out,&(binding,n,stage)) in words.chunks_exact_mut(3).zip(rows){
        out.copy_from_slice(&[binding as u64,n,stage_code(stage) as u64]);
    }
    &words[..rows.len()*3]
}
'''

def emit(s):
    s=s.replace('bound: (false, None, None),\n            bound_zero: false,','bound: [0;4],')
    s=s.replace('bound: (bool, Option<u32>, Option<u32>),\n    bound_zero: bool,','bound: [u32;4],')
    s=s.replace('if !self.bound.0 {','''let actions=k::rc_emit_bind(&mut self.bound,pipeline,geometry).unwrap();
        assert!(actions<8);
        if actions&1!=0 {''').replace('if self.bound.1 != Some(pipeline) {','if actions&2!=0 {')
    s=s.replace('if geometry != u32::MAX && self.bound.2 != Some(geometry) {','if actions&4!=0 {')
    s=splice(s,'        self.bound = (','        core\n','')
    s=splice(s,'        let instances = if span_start','    /// Draws `range`','''        let scratch=if span_start!=0 {self.zero_base.find(self.producer,span_start,span_end)}else{None};
        let mut dst=[0;4];
        match k::rc_emit_draw(&mut self.bound,indexed,first,count,base as u32,span_start,span_end,scratch.is_some(),&mut dst).unwrap(){
            0=>(),1=>self.w.push(Command::SetBindGroup(0,scratch.unwrap())),
            2=>self.w.push(Command::SetBindGroup(0,core[self.now])),_=>unreachable!()
        }
        let elements=Span{start:dst[0],end:dst[1]};
        let instances=Span{start:dst[2],end:dst[3]};
        self.w.commands.push(if indexed{Command::DrawIndexed(elements,base,instances)}else{Command::Draw(elements,instances)});
    }

''')
    return splice(s,'            if !ignore_clip {','            self.draw_span(core, indexed, range, span);','''            let rect=if !ignore_clip && clip!=0{scissor(clip)}else{None};
            match k::rc_emit_clip(*current_clip as u32,clip as u32,ignore_clip,rect.is_some()).unwrap(){
                0=>continue,1=>(),2=>{self.w.push(Command::SetScissor(full.clone()));*current_clip=0;}
                3=>{self.w.push(Command::SetScissor(rect.unwrap()));*current_clip=clip;}
                _=>unreachable!()
            }
''')

def zero(s):
    s=s.replace('const ALIGN: usize = 256;','')
    s=splice(s,'        let mut needed:','        if needed.is_empty()', '''        let mut needed=Vec::new();
        for plan in planned.iter().flatten(){
            for batch in &plan.batches{
                for &(start,end) in &batch.spans{needed.extend([plan.producer as u32,start,end]);}
            }
        }
        let unique=k::rc_zero_spans(&mut needed).unwrap() as usize;
        assert!(unique<=needed.len()/3);
        needed.truncate(3*unique);
''')
    s=s.replace('Vec::with_capacity(needed.len());','Vec::with_capacity(unique);').replace(
        'for (producer, start, end) in needed {','''for row in needed.chunks_exact(3){
            let (producer,start,end)=(row[0] as usize,row[1],row[2]);''')
    s=s.replace('(data.len() + (ALIGN - 1)) & !(ALIGN - 1)','k::rc_zero_offset(data.len() as u64).unwrap() as usize')
    return s.replace('(data.len().max(ALIGN)).next_power_of_two() as u64','k::rc_zero_capacity(data.len() as u64).unwrap()')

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
    s=s.replace('row[at.expect("the attachment found or made")].views += 1;', '''let views=&mut row[at.expect("the attachment found or made")].views;
    *views=u32::try_from(k::rc_msaa_views(*views,true).unwrap()).unwrap();''')
    s=s.replace('row[at].views -= 1;', 'row[at].views=u32::try_from(k::rc_msaa_views(row[at].views,false).unwrap()).unwrap();')
    s=s.replace('at.is_none_or(|at| at == *size)','k::rc_msaa_release(at.is_none(),at.unwrap_or_default()[0],at.unwrap_or_default()[1],size[0],size[1]).unwrap()')
    return splice(s,'        Some((size, format)) == drawing','    };\n    held.iter()','''        k::rc_msaa_keep(Some((size,format))==drawing,format==Format::Depth32Float,
            format==gpu.target_format,presented(size),named.is_some_and(|targets|
            targets.values().any(|t|t.size==size && t.format==format))).unwrap()
''')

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
                       ('gpu/pipelines',pipelines),('buffers',buffers),('zero_base',zero)]:
        p=src/(file+'.rs')
        p.write_text(adapt(p.read_text()).replace('k::rc_','crate::rc_native::rc_'))
