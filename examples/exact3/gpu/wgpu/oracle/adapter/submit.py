from .install import body,replace,here,copy

def submit(src):
    copy(here/'tag.rs',src)
    with (src/'lib.rs').open('a') as stream: stream.write('\nmod tag;\n')
    p=src/'submit.rs'
    s=p.read_text()
    s=body(s,'resolve(','''
    let mut cx=Context::from_waker(Waker::noop());
    scopes.retain_mut(|(index,future)|{
        let answer=future.as_mut().poll(&mut cx);
        let done=match answer{Poll::Pending=>0,Poll::Ready(None)=>1,Poll::Ready(Some(_))=>2};
        match k::wg_scope(done,refusal.is_some(),refusal.as_ref().map_or(0,|r|r.command_index),*index).unwrap(){
            1=>true,0=>false,
            2=>{
                let Poll::Ready(Some(e))=answer else{unreachable!()};
                *refusal=Some(Refusal{command_index:*index,reason:explain(*index,&e).unwrap_or_else(||
                    format!("wgpu validation: {e}; fix: repair this command's descriptor"))});
                false
            }
            _=>unreachable!()
        }
    });
    scopes.is_empty()''')
    for size in ['d.size','*size']:
        s=replace(s,size+' <= limits.max_buffer_size','k::wg_limit('+size+',limits.max_buffer_size).unwrap()')
    s=replace(s,'if d.layers > limit {','let decision=k::wg_dimensions(d.size.width,d.size.height,d.layers,limits.max_texture_dimension_2d,limit).unwrap();if decision==2 {')
    s=replace(s,'''d.size.width <= limits.max_texture_dimension_2d
                        && d.size.height <= limits.max_texture_dimension_2d''','decision==0')
    a=s.index('(u64::from(d.size.width)',s.index('Command::ReadTexture'))
    b=s.index('\n                }',a)
    s=s[:a]+'''k::wg_read_limit(d.size.width,d.size.height,d.format as u32,limits.max_buffer_size).unwrap()'''+s[b:]
    a=s.index('self.surfaces\n')
    b=s.index('\n                }',a)
    s=s[:a]+'''let size=self.surfaces.get(surface).map(|(_,s)|s);
                    k::wg_canvas_copy(size.is_some(),size.map_or(0,|s|s.width),size.map_or(0,|s|s.height),d.size.width,d.size.height,d.format as u32,d.usage.0).unwrap()'''+s[b:]
    s=replace(s,'if !d.usage.contains(TextureUsage::TEXTURE_BINDING) {','if !k::wg_present_limit(true,d.usage.0).unwrap(){')
    s=replace(s,'if create_key(command).is_some() {','if k::wg_create(crate::tag::tag(command)).unwrap(){')
    s=replace(s,'if pending_pipelines.len() == 1 || serial {','''let total=pending_pipelines.len() as u32;
            let workers=k::wg_workers(total,std::thread::available_parallelism().map_or(4,|n|n.get() as u32),serial).unwrap() as usize;
            if workers==1 {''')
    a=s.index('                let workers = std::thread::available_parallelism()')
    b=s.index('                let built:',a)
    s=s[:a]+'''                let chunk_size=k::wg_chunk(total,workers as u32).unwrap() as usize;
'''+s[b:]
    s=replace(s,'let mut pending_pipelines: Vec<(usize, Handle<RenderPipeline>, &PipelineDesc)> = Vec::new();','''let (pending_pipelines,total)={
            let tags:Vec<_>=frame.commands.iter().map(crate::tag::tag).collect();
            let mut rows=vec![k::WgPipeline::default();tags.len()];
            let used=k::wg_pipelines(&tags,&mut rows).unwrap();
            (rows,used)
        };
        #[cfg(not(target_arch = "wasm32"))]
        let mut jobs=pending_pipelines[..total as usize].iter().peekable();''')
    s=replace(s,'''if let Command::CreateRenderPipeline(h, d) = command {
                pending_pipelines.push((index, *h, d));''','''if jobs.peek().is_some_and(|row|row.command as usize==index) {
                jobs.next();''')
    s=replace(s,'if !pending_pipelines.is_empty() {','if total!=0 {')
    s=replace(s,'let total=pending_pipelines.len() as u32;', '')
    s=replace(s,'for (index, _, _) in pending_pipelines {','for row in &pending_pipelines[..total as usize] {let index=row.command as usize;')
    s=replace(s,'for chunk in pending_pipelines.chunks(chunk_size) {','''let mut first=0;
                        while first<total {
                            let end=k::wg_worker_end(total,first,chunk_size as u32).unwrap();
                            let chunk=&pending_pipelines[first as usize..end as usize];
                            first=end;''')
    s=replace(s,'.map(|&(cmd_idx, h, d)| {','''.map(|row| {
                                        let cmd_idx=row.command;
                                        let Command::CreateRenderPipeline(h,d)=&frame.commands[cmd_idx as usize] else{unreachable!()};''')
    s=s[:s.index('    fn open_pass_encoder(')]+s[s.index('    fn finish('):]
    s=body(s,'finish(', (here/'finish.rs').read_text())
    p.write_text(s)
    p=src/'execute.rs'
    s=p.read_text()
    s=replace(s,'if !deferred_pass_time {','if crate::k::wg_fallback_time(false,false,deferred_pass_time).unwrap(){')
    s=s[:s.index('    pub(crate) fn alloc(')]+s[s.index('    pub(crate) fn encode_resolve('):]
    s=s.replace('    capacity: u32,','').replace('            capacity: count,','')
    s=replace(s,'    passes: Vec<u32>,','    pub(crate) rows: Vec<crate::k::WgPass>,')
    s=replace(s,'    overflow: Vec<u32>,','    pub(crate) counts: [u32;2],')
    s=replace(s,'raw: &wgpu::Device, pass_count: u32','raw: &wgpu::Device, pass_count: u32,total:u32')
    s=replace(s,'passes: Vec::with_capacity(count as usize),','rows: vec![Default::default();total as usize],')
    s=replace(s,'overflow: Vec::new(),','counts:[0;2],')
    s=replace(s,'self.passes.len() as u32','self.counts[0]')
    s=replace(s,'ts.passes.is_empty()','ts.counts[0]==0')
    s=replace(s,'let passes = ts.passes;','let rows=ts.rows;')
    s=replace(s,'let overflow = ts.overflow;','let [measured,total]=ts.counts;')
    s=replace(s,'for (slot, pass) in passes.into_iter().enumerate() {','for &crate::k::WgPass{id:pass,slot} in &rows[..measured as usize] {')
    s=replace(s,'for pass in overflow {','for &crate::k::WgPass{id:pass,..} in &rows[measured as usize..total as usize] {')
    s=replace(s,'        let count=bytes/16;', '')
    p.write_text(s)
