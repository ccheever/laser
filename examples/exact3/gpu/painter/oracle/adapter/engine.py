from pathlib import Path
import shutil
here=Path(__file__).parent

def splice(file,start,end,body):
    src=file.read_text()
    i=src.index(start)
    j=src.index(end,i)
    file.write_text(src[:i]+body+'\n'+src[j:])

def install(src,replace):
    file=src/"gpu.rs"
    with file.open('a') as f:
        for name in ['state','flight']:
            f.write('\n'+(here/(name+'.rs')).read_text())
    replace(file,'fn fits(', 'gp_engine::gp_fits(instances,atlas).unwrap()')
    replace(file,'fn atlas_capacity(', 'gp_engine::gp_capacity(used).unwrap()')
    replace(file,'pub fn charged_bytes(', 'gp_engine::gp_charged(self.resources.is_some()).unwrap()')
    replace(file,'pub fn can_encode(', 'gp_engine::gp_can_encode(&self.state_words()).unwrap()')
    replace(file,'pub fn observe_replies(', '''for reply in replies {self.forward_reply(reply,false);}
        self.fault.clone().map_or(Ok(()),Err)''')
    replace(file,'pub fn observe_embedded_replies(', '''for reply in replies {self.forward_reply(reply.clone(),true);}
        self.fault.clone().map_or(Ok(()),Err)''')
    replace(file,'pub fn reset_for_generation(','''let mut s=self.state_words();
        assert!(gp_engine::gp_reset(&mut s,false).unwrap());
        self.apply_words(&s);
        self.glyph_cache.clear();
        self.other.clear();''')
    splice(file,'        if self.creating == Some(old_id)', '        self.glyph_cache.rebind_submission', '''        let mut s=self.state_words();
        assert!(gp_engine::gp_rebind(&mut s,old_id.0,new_id.0).unwrap());
        self.apply_words(&s);''')
    splice(file,'        if self.trimming || self.creating.is_some()', '        let in_flight:', '''        let slot=match gp_engine::gp_begin(&self.state_words(),replay.batches.is_empty(),
            replay.last.is_some(),replay.last.map_or(0,|v|v.0),replay.view.generation!=generation).unwrap(){
            i@0..=1=>i as usize,
            2=>return Ok((Progress::Pending,None)),
            3=>return Ok((Progress::Complete,None)),
            4=>return Err("stale canvas generation".into()),
            5=>return Err("painter handle range exhausted".into()),
            _=>unreachable!(),
        };''')
    splice(file,'        let id = self.id();','        // A one-texel readback', '''        let mut s=self.state_words();
        let flags=packed_flags(scratch,glyph_ready,blur_ready);
        assert!(gp_engine::gp_commit(&mut s,slot as u32,pipelines,flags).unwrap(),"submission ID exhausted");
        self.resources=Some(r);
        self.apply_words(&s);
        let id=next_id;''')
    splice(file,'        if self.fatal\n','        let destroy = r.destroy(','''        let mut s=self.state_words();
        let code=gp_engine::gp_trim(&mut s).unwrap();
        self.apply_words(&s);
        match code {
            0=>{},
            2=>return Ok((Progress::Pending,None)),
            3=>return Ok((Progress::Complete,None)),
            5=>panic!("submission ID exhausted"),
            6=>return Err(self.fault.clone().unwrap()),
            _=>unreachable!()
        }
        let id=SubmissionId(s[12]);
        let r=self.resources.unwrap();''')
    file=src/'resources.rs'
    replace(file,'pub fn h<K>(', '''let index=gp_engine::gp_handle(self.base,offset).unwrap();
        Handle::new(u32::try_from(index).expect("painter handle index overflow"),self.generation)''')
    replace(file,'fn pipeline(', 'gp_engine::gp_pipeline(i).unwrap()')
    replace(file,'fn blur_group_offset(', '''debug_assert!((tile_idx as usize)<BLUR_MAX_TILES_PER_SUBMISSION);
        gp_engine::gp_blur_group(flight_slot,tile_idx,vertical).unwrap()''')
    replace(file,'fn blur_uniform_offset(', 'gp_engine::gp_blur_offset(flight_slot,tile_idx,vertical).unwrap()')
    file=src/'shaders.rs'
    for asset in (here.parent.parent/'wgsl').glob('*.wgsl'):
        shutil.copyfile(asset,src/asset.name)
    splice(file,'macro_rules! painter_wgsl','#[cfg(not(exact_baked_shaders))]\npub const PAINTER_WGSL',
        'macro_rules! painter_wgsl { () => {include_str!("painter.wgsl")}; }')
    replace(file,'pub fn vertex_layout(','''let mut d=[0;11];
        assert!(gp_engine::gp_vertex_layout(&mut d).unwrap());
        VertexLayout{stride:d[0] as u64,step:match d[1]{1=>VertexStep::Instance,_=>unreachable!()},
        attributes:d[2..].chunks_exact(3).map(|p|VertexAttribute{
            format:match p[0]{3=>VertexFormat::Float32x4,4=>VertexFormat::Uint32,_=>unreachable!()},
            offset:p[1] as u64,location:p[2]}).collect()}''')
    file=src/'encode.rs'
    splice(file,'            let used = instances.len() as u32 + STRIDE;', '                batch.group = None;', '''            let left=s.width-batch.leading;
            let width=gp_engine::gp_span_width(instances.len() as u32,glyph_upload_bytes,atlas.len() as u32,
                left,!s.bytes.is_empty(),matches!(batch.ink,Ink::Shaded(_))).unwrap();
            if width==0 {break}
            if let Some((i,a))=batch.group {
                if !steps.is_empty() && !gp_engine::gp_group(instances.len() as u32,glyph_upload_bytes,
                    atlas.len() as u32,i,a).unwrap(){break}''')
    splice(file,'            let left = s.width - batch.leading;', '            let x = s.x + batch.leading;', '')
    splice(file,'            instances.extend(\n                [x as f32','            if let Some(Step::Draw(pipe,', '''            let mut record=[0;36];
            assert!(gp_engine::gp_instance((x as f32).to_bits(),(s.y as f32).to_bits(),
                (width as f32).to_bits(),1f32.to_bits(),origin,&batch.ink.sample(x,s.y).map(f32::to_bits),
                &mut record).unwrap());
            instances.extend(record);''')
    splice(file,'            let used = instances.len() as u32 + STRIDE;', '            match state.glyph_cache.place(', '''            let est=state.glyph_cache.planned_upload_bytes(next_glyph.key,&next_glyph.bitmap);
            if !gp_engine::gp_glyph_fits(instances.len() as u32,glyph_upload_bytes,atlas.len() as u32,
                est,steps.is_empty()).unwrap(){break}''')
    splice(file,'                    instances.extend(\n                        [\n                            g.screen_x,','                    if let Some(Step::Draw(p,', '''                    let mut record=[0;36];
                    assert!(gp_engine::gp_instance(g.screen_x.to_bits(),g.screen_y.to_bits(),
                        f32::from(cached.width).to_bits(),f32::from(cached.height).to_bits(),origin,
                        &g.color.map(f32::to_bits),&mut record).unwrap());
                    instances.extend(record);''')
    file=src/'glyph.rs'
    splice(file,'struct Shelf {','/// Dual-atlas shelf-packing',(here/'atlas.rs').read_text())
    replace(file,'pub fn cached_count(', '(self.alpha.words[4]+self.color.words[4]) as usize')
    replace(file,'pub(crate) fn glyph_upload_staging_bytes(', '''u32::try_from(gp_engine::gp_staging(bitmap.width,bitmap.height,
        bitmap.format==GlyphFormat::Rgba8).unwrap()).unwrap()''')
    color_body='''let mut dst=[0;4];
        assert!(gp_engine::gp_ink(u32::from_be_bytes([c.r,c.g,c.b,c.a]),1.,false,&mut dst).unwrap());
        dst.map(f32::from_bits)'''
    replace(src/'gpu_blur.rs','pub(crate) fn premul_color(',color_body)
    replace(src/'glyph.rs','pub(crate) fn run_premul_color(','''let c=default_color;
        let mut dst=[0;4];
        let rgba=if color_rgba==0 {u32::from_be_bytes([c.r,c.g,c.b,c.a])}else{color_rgba};
        assert!(gp_engine::gp_ink(rgba,1.,false,&mut dst).unwrap());
        dst.map(f32::from_bits)''')
    replace(src/'gpu.rs','fn solid(', 'let c=color; Self::Solid({'+color_body.replace(',1.,false',',alpha,false')+'})')
    file=src/'destination.rs'
    replace(file,'pub(crate) fn entry(', '''let e=gp_copy::gp_entry(self as u32).unwrap();
        (e!=u32::MAX).then_some(e as usize)''')
    splice(file,"/// The spans of one shape","/// The most a list","")
    file.write_text(file.read_text().split("/// A list's destination reads as they are planned")[0]
        +(here/'copies.rs').read_text())
    shutil.copyfile(here/'builders.rs',src/'builders.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('mod builders;\n')
    file=src/'path.rs'
    for name,tag,params in [('move_to',0,'x,y'),('line_to',1,'x,y'),('quad_to',2,'x,y,u,v'),('cubic_to',3,'x,y,u,v,a,b'),('close',5,'')]:
        replace(file,'pub fn '+name+'(',f'crate::builders::append(&mut self.0,{tag},&[{params}]);self')
    replace(file,'pub fn rect(', 'Self(crate::builders::rect(&[x,y,w,h]))')
    replace(file,'pub fn round_rect(', 'Self(crate::builders::rect(&[x,y,w,h,radii[0],radii[1],radii[2],radii[3]]))')
    replace(file,'pub fn translate(', 'crate::builders::matrix(1,&[x,y])')
    replace(file,'pub fn scale(', 'crate::builders::matrix(2,&[x,y])')
    replace(file,'pub fn rotate(', 'crate::builders::matrix(3,&[radians])')
    replace(file,'pub fn multiply(', 'crate::builders::matrix(4,&[self.0,rhs.0].concat())')
    replace(file,'pub(crate) fn arc(', '''assert_eq!(depth,0);
        let mut src=t.0.map(f32::to_bits).to_vec();
        for p in [o,a,b]{src.extend(p.map(f32::to_bits))}
        let mut credit=[left.0 as u64];
        let result=crate::adapter::output(|dst|gp_k::gp_arc_points(&src,&mut credit,dst).unwrap());
        left.0=credit[0] as usize;
        out.extend(result?.chunks_exact(2).map(|p|[f32::from_bits(p[0]),f32::from_bits(p[1])]));
        Ok(())''')
    file=src/'gpu.rs'
    splice(file,'            let j = (i..s.bytes.len())','            let piece = RowSpan', '''            let j=gp_engine::gp_coverage_run(&s.bytes,i as u32).unwrap() as usize;''')
    splice(file,'            if (op.reads_destination()', '                let shape = clips.apply(shape).spans;', '''            let floor=if let Ink::Floored(c)=&ink{Some(c[3])}else{None};
            let route=gp_engine::gp_route(op as u32,fractional,ink.transparent(),floor.is_some(),floor.unwrap_or(255) as u32).unwrap();
            if route==1 {''')
    splice(file,'            if op == CompositeOp::Copy {','                push(clips.extent()', '            if route&2!=0 {')
    splice(file,'            if op.unbounded() && op != CompositeOp::Copy {','                // Where the clip admits', '            if route&4!=0 {')
    splice(file,'                Ink::Floored(c) if op == CompositeOp::SourceOver', '                        let added = Ink::Solid', '''                Ink::Floored(c) if route==16 => {
                    {
                        let mut dst=[0;3];
                        assert!(gp_engine::gp_diminish(c[3] as u32,&mut dst).unwrap());
                        let [e,k,lower_alpha]=dst.map(f32::from_bits);''')
    file.write_text(file.read_text().replace('0., e / k]', '0., lower_alpha]'))
    splice(file,'                _ if op.reads_destination() => {}','                _ => {}',
           '                _ if route&8!=0 => push(shape,ink,op as u32),')
    splice(file,'                    match blur_samples(path, *sigma, width, height)', '                    let blurred =', '''                    let n=blur_samples(path,*sigma,width,height).unwrap_or(u64::MAX);
                    if gp_engine::gp_admit(4,0,OVERLAY,false,false,sigma.to_bits(),n,&mut blur_left).unwrap()!=0{
                        refused=Some(format!("a list's shadow blurs exceed the painter's {BLUR_SAMPLES} samples; draw smaller blurs"));
                        break;
                    }''')
    file.write_text(file.read_text().replace('if !sigma.is_finite() || *sigma < 0.0 {',
        'if gp_engine::gp_admit(8,0,OVERLAY,false,false,sigma.to_bits(),0,&mut blur_left).unwrap()!=0 {'))
    file=src/'resources.rs'
    with file.open('a') as f:
        f.write((here/'resources.rs').read_text())
    for method,section,dim,fmt in [('setup',0,'dim','Format::R8Unorm'),('create_scratch',1,'0','target_format'),
            ('create_glyph_resources',2,'dim','Format::R8Unorm'),('create_blur_resources',3,'0','target_format')]:
        replace(file,'pub fn '+method+'(',f'self.request(frame,{section},key,{dim},{fmt})')
    replace(file,'pub fn create_pipeline(', 'self.pipeline_request(frame,i,target_format)')
    replace(file,'pub fn destroy(', 'self.releases(pipelines,scratch as u32|((glyph as u32)<<1)|((blur as u32)<<2))')
    file=src/'encode.rs'
    file.write_text(file.read_text().split('    // Lazily create')[0]+'''    issue(state,replay,&steps,&blur_tiles);
    true
}
'''+(here/'steps.rs').read_text()+(here/'passes.rs').read_text())
    file=src/'glyph.rs'
    with file.open('a') as f:
        f.write((here/'positions.rs').read_text())
    replace(file,'pub(crate) fn prepare_doc(', 'positioned(origin,doc,default_color,rast,raster_cache)')
    replace(file,'pub(crate) fn clip_glyph_to_mask(', 'clipped(g,clip,canvas_w,canvas_h)')
