from pathlib import Path
from .engine import splice
here=Path(__file__).parent

def install(src,replace):
    lib=src/'lib.rs'
    code=lib.read_text()
    assert code.count("self.0.push(PainterCommand::")==5
    lib.write_text(code.replace("self.0.push(PainterCommand::","gpu::publish(&mut self.0,PainterCommand::"))
    with (src/'path.rs').open('a') as f:
        f.write("\npub(crate) fn unpack_path(p:&[u32])->Path {Path(p.chunks_exact(7).map(crate::builders::unpack).collect())}\n")
    file=src/'gpu.rs'
    with file.open('a') as f:
        f.write((here/'turn.rs').read_text())
    replace(file,'pub fn step(', 'self.drive_k(device,Some(replay),false)')
    replace(file,'pub fn trim_step(', 'self.drive_k(d,None,false)')
    replace(file,'pub fn trim(', 'self.drive_k(d,None,true).map(|_|())')
    for method,suffix in [('replay',''),('replay_with_rasterizer',',rasterizer')]:
        constructor='new_with_rasterizer' if suffix else 'new'
        replace(file,'pub fn '+method+'(',f'''let mut job=Replay::{constructor}(canvas,view,width,height,list{suffix});
            self.drive_k(d,Some(&mut job),true).map(|_|())''')
    file.write_text(file.read_text().replace('dim.clamp(16, crate::glyph::GLYPH_ATLAS_DIM)','gp_driver::gp_dimension(dim).unwrap()'))
    code='''let have=packed_flags(self.scratch,self.glyph_ready,self.blur_ready) as u32;
        let need=packed_flags(replay.reads,replay.uses_glyphs,replay.uses_blur) as u32;
        let keys=packed_flags(self.destination.is_some(),self.glyph_shader.is_some(),self.blur_shader.is_some()) as u32;
        let setup=gp_driver::gp_setup(self.resources.is_some(),have,need,keys).unwrap();
        if setup==16'''
    s=file.read_text().replace('if replay.reads && self.destination.is_none()',code)
    s=s.replace('if replay.uses_glyphs && self.glyph_shader.is_none()', 'if setup==32')
    s=s.replace('if replay.uses_blur && self.blur_shader.is_none()', 'if setup==64')
    for bit,condition in [(1,'reads'),(2,'uses_glyphs'),(4,'uses_blur')]:
        s=s.replace('&& replay.'+condition+'\n',f'&& setup&{bit}!=0\n')
    file.write_text(s)
    splice(file,'        if !encoded {','        let mut s=self.state_words();','''        let status=gp_driver::gp_finish(encoded,replay.batches.is_empty(),
            replay.last.is_some() && self.slots.contains(&replay.last),!in_flight.is_empty()).unwrap();
        if status!=0 {
            out.commands.truncate(start_cmds);
            out.bytes.truncate(start_bytes);
            return match status{
                1=>Ok((Progress::Pending,None)),
                2=>Ok((Progress::Complete,None)),
                _=>Err("glyph atlas cannot fit glyph batch even with zero submissions in flight".into())
            }
        }''')
    file=src/'encode.rs'
    splice(file,'    items: std::collections::VecDeque<T>,','/// Encode up to one submission', '''    items: Vec<Option<T>>,
    head:u32,
}
impl<T> BatchQueue<T>{
    pub(crate) fn new(items:std::collections::VecDeque<T>)->Self{
        Self{items:items.into_iter().map(Some).collect(),head:0}
    }
    pub(crate) fn is_empty(&self)->bool { self.front().is_none() }
    pub(crate) fn front(&self)->Option<&T> {
        let mut cursor=self.head;
        let i=gp_driver::gp_queue(&mut cursor,self.items.len() as u32,false).unwrap();
        self.items.get(i as usize)?.as_ref()
    }
    pub(crate) fn pop_front(&mut self)->Option<T> {
        let i=gp_driver::gp_queue(&mut self.head,self.items.len() as u32,true).unwrap();
        self.items.get_mut(i as usize)?.take()
    }
    #[cfg(test)]
    pub(crate) fn consumed_moves(&self)->u64 {self.head.into()}
}
''')
    replace(file,'pub(crate) fn encode(', 'encode_loans(state,replay)')
    with file.open('a') as f:
        for unit in ['uploads','draw','producer','pair']:
            f.write((here/(unit+'.rs')).read_text())
    replace(src/'glyph.rs','fn sample(&self, x: u32, y: u32)', '''let mut color=[0;4];
        assert!(gp_driver::gp_sample(x,y,self.origin_x,self.origin_y,self.width,
            self.alpha,&self.bitmap.pixels,&mut color).unwrap());
        color.map(f32::from_bits)''')
    file=src/'gpu.rs'
    with file.open('a') as f:
        f.write((here/'commands.rs').read_text())
        f.write((here/'publish.rs').read_text())
    splice(file,'        for cmd in &list.0 {','            let clip = if OVERLAY', '''        let mut records=vec![0;2];
        assert!(gp_engine::gp_list_init(&mut records).unwrap());
        for (i,c) in list.0.iter().enumerate(){
            let (tag,v)=command_words(c,i as u32);
            records.resize(records.len()+2+v.len(),0);
            assert!(gp_engine::gp_append(&mut records,tag,&v).unwrap());
        }
        let mut position=[2,0];
        while position[0]<records[0] {
            let from=position[0];
            let slot=gp_engine::gp_visit(&records,&mut position).unwrap();
            let cursor=position[0];
            let cmd=&list.0[slot as usize];''')
    splice(file,'            let (shape, ink, op) = match cmd {','                PainterCommand::Save if !OVERLAY', '''            let mut args=[0;5];
            assert!(gp_driver::gp_request(&records[from as usize..cursor as usize],
                scissor.width==0 || scissor.height==0,&mut args).unwrap());
            let [tag,op,empty,sigma,barrier]=args;
            if barrier!=0 {plan.close();}
            let status=gp_engine::gp_admit(tag,op,OVERLAY,empty!=0,rasterizer.is_some(),sigma,0,&mut blur_left).unwrap();
            match status {
                0=>{},
                1=>continue,
                2=>{refused=Some("Overlays accept source-over fills and strokes, glyphs and blur rectangles. Use Replay::new_with_rasterizer for other commands".into());break},
                4=>{refused=Some("a list contains GlyphRuns without a glyph rasterizer; fix: construct Replay::new_with_rasterizer".into());break},
                5=>{refused=Some("BlurRect sigma must be finite and non-negative".into());break},
                _=>unreachable!()
            }
            let (shape, ink, op) = match cmd {''')
    splice(file,'                    plan.close();','                    let (prepared, decos)', '                    let rast=rasterizer.as_deref_mut().unwrap();')
    splice(file,'                    plan.close();','                    let clip_mask = match clip', '')
    splice(file,'                PainterCommand::Save\n                | PainterCommand::Restore','            };\n\n            // The overlay match', '')
    code=file.read_text().replace(' if !OVERLAY || *op == CompositeOp::SourceOver =>',' =>').replace(' if !OVERLAY =>',' =>')
    code=code.replace('                    if path.verbs().is_empty() {\n                        continue;\n                    }','')
    file.write_text(code)
    replace(src/'lib.rs','fn default() -> Self', '''let mut v=[0;4];assert!(gp_engine::gp_default_style(&mut v).unwrap());
        Self{width:f32::from_bits(v[0]),cap:[LineCap::Butt, LineCap::Round, LineCap::Square][v[1] as usize],
          join:[LineJoin::Miter,LineJoin::Round,LineJoin::Bevel][v[2] as usize],miter_limit:f32::from_bits(v[3])}''')
    replace(src/'resources.rs','pub(crate) fn append(','''let at=frame.bytes.len();
        frame.bytes.resize(at+b.len(),0);
        let range=gp_driver::gp_bytes(&mut frame.bytes,at as u32,b).unwrap();
        assert_ne!(range,u64::MAX);
        ByteRange{offset:range as u32,length:(range>>32) as u32}''')
    file=src/'gpu.rs'
    code=file.read_text().replace('std::collections::HashMap::<GlyphKey, Option<Arc<GlyphBitmap>>>::new()',
        'crate::glyph::RasterLoans::default()')
    file.write_text(code.replace('prepare_doc(*origin, doc,','crate::glyph::positioned(*origin, doc,'))
    file=src/'glyph.rs'
    code=file.read_text().replace('pending_uploads: Vec<GlyphUpload>', 'pending_uploads: UploadLoans')
    code=code.replace('pending_uploads: Vec::new()', 'pending_uploads: UploadLoans::new()')
    code=code.replace('uploads: &mut Vec<GlyphUpload>', 'uploads: &mut UploadLoans')
    file.write_text(code+'\n'+(here/'pending.rs').read_text())
    replace(file,'pub fn take_uploads(', 'self.pending_uploads.drain()')
    splice(file,'        if let Some(hit) = self.alpha.get(key, submission)', '        let bmp = rasterizer.rasterize(', '''        match gp_driver::gp_cached(self.alpha.contains(key),self.color.contains(key)).unwrap(){
            0=>return self.alpha.get(key,submission),
            1=>return self.color.get(key,submission),
            2=>{},
            _=>unreachable!()
        }''')
    file=src/'gpu.rs'
    replace(file,'pub(crate) fn sample(&self, x: u32, y: u32)', '''let (tag,words)=match self {
            Self::Solid(c)=>(0,c.map(f32::to_bits)),
            Self::Shaded(_)=>(1,[0;4]),
            Self::Floored(c)=>(2,c.map(u32::from)),
        };
        let mut dst=[0;4];
        match gp_engine::gp_sample_ink(tag,&words,&mut dst).unwrap(){
            0=>dst.map(f32::from_bits),
            1=>{let Self::Shaded(s)=self else{unreachable!()};s.sample(x,y)},
            _=>unreachable!()
        }''')
    replace(file,'fn transparent(&self)', '''let (tag,alpha)=match self{
            Self::Solid(c)=>(0,c[3].to_bits()),
            Self::Shaded(_)=>(1,0),
            Self::Floored(c)=>(2,c[3].into()),
        };
        gp_engine::gp_transparent(tag,alpha).unwrap()''')
    code=file.read_text().replace('Ink::Solid(c.map(|v| f32::from(v) / 255.))','Ink::Solid(Ink::Floored(c).sample(0,0))')
    for feature in ['uses_glyphs','uses_blur']:
        code=code.replace('let mut '+feature+' = false;', '').replace(feature+' = true;', '')
    file.write_text(code)
    splice(file,'        let reads = batches.iter().any','        Self {','''        let rows: Vec<_>=batches.iter().flat_map(|b|
            [b.pipeline,b.glyphs.is_some() as u32,b.blur_tiles.is_some() as u32]).collect();
        let flags=gp_engine::gp_features(&rows).unwrap();
        let (reads,uses_glyphs,uses_blur)=(flags&1!=0,flags&2!=0,flags&4!=0);''')
