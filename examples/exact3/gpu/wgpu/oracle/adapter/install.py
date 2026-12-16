"""Substitute policy calls only in a disposable GPU workspace."""
from pathlib import Path
from shutil import copy

here=Path(__file__).parent
def body(text,name,code):
    start=text.index('{',text.index('fn '+name))+1
    depth=1
    i=start
    while depth:
        depth+=(text[i]=='{')-(text[i]=='}')
        i+=1
    return text[:start]+'\n'+code+'\n'+text[i-1:]

def replace(text,a,b):
    assert a in text,a
    return text.replace(a,b)

def install(src):
    (src/'convert.rs').write_text((here/'convert.rs').read_text()+'\n'+(here.parent/'dictionary.rs').read_text().split('pub const ERRORS')[0])
    from .surface import surfaces
    surfaces(src)
    p=src/'window.rs'
    s=body(p.read_text(),'pick(','''pick_color(offered,wgpu::SurfaceColorSpaces::empty(),WindowColor::Sdr).map(|p|p.0)''')
    s=replace(s,'fn pick(', '#[cfg(test)] fn pick(')
    s=body(s,'pick_color(','''
    use wgpu::{SurfaceColorSpace as C,TextureFormat as F};
    match k::wg_color(offered.contains(&F::Bgra8Unorm),offered.contains(&F::Rgba8Unorm),rgba16f_spaces.contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB_LINEAR),color==WindowColor::Hdr).unwrap(){
        1=>Ok((F::Bgra8Unorm,C::Auto)),
        2=>Ok((F::Rgba8Unorm,C::Auto)),
        3=>Ok((F::Rgba16Float,C::ExtendedSrgbLinear)),
        _=>Err(format!("the window offers no Bgra8Unorm or Rgba8Unorm surface, only {offered:?}; fix: open it on a display with an 8-bit format"))
    }''')
    s=body(s,'mode(','''[wgpu::PresentMode::Fifo,wgpu::PresentMode::Mailbox][k::wg_mode(offered.contains(&wgpu::PresentMode::Mailbox)).unwrap() as usize]''')
    s=body(s,'readback_format(','''match k::wg_readback(format==wgpu::TextureFormat::Bgra8Unorm,format==wgpu::TextureFormat::Rgba16Float).unwrap(){2=>Format::Bgra8Unorm,6=>Format::Rgba16Float,0=>Format::Rgba8Unorm,_=>unreachable!()}''')
    s=body(s,'is_hdr(','''k::wg_hdr(self.format==wgpu::TextureFormat::Rgba16Float,self.color_space==wgpu::SurfaceColorSpace::ExtendedSrgbLinear).unwrap()''')
    s=body(s,'describe(','''
        let format=format!("{:?}",self.format);
        let space=format!("{:?}",self.color_space);
        let mode=format!("{:?}",self.mode);
        let write=|dst:&mut [u8]| k::wg_setup(format.as_bytes(),space.as_bytes(),mode.as_bytes(),self.latency,dst).unwrap() as usize;
        let mut bytes=vec![0;write(&mut [])];
        assert_eq!(write(&mut bytes),bytes.len());
        String::from_utf8(bytes).unwrap()''')
    s=body(s,'give_back<','''let again=k::wg_give_back(held.is_some(),reclaims).unwrap();drop(held);if again {configure()}else{Ok(())}''')
    s=body(s,'arm_read<','''
    let request=|done|k::wg_arm(setup.usage.contains(wgpu::TextureUsages::COPY_SRC),done).unwrap();
    let candidate=Setup::project(k::wg_candidate(&setup.row(WindowColor::Sdr),true,0).unwrap());
    let mut action=request(0);
    if action==3 {
        *held=None;
        let result=configure(candidate);
        action=request(if result.is_ok(){1}else{2});
        if action==8 {return result;}
    }
    assert_eq!(action,4);
    *setup=candidate;
    *read=Some(into);
    Ok(())''')
    s=body(s,'set_latency<','''
    let request=|done|k::wg_latency(setup.latency,latency,done).unwrap();
    match request(0){
        0=>Ok(()),
        8=>Err(format!("window frame latency {latency} is out of range; fix: choose a latency in 1..=3")),
        3=>{
            let candidate=Setup::project(k::wg_candidate(&setup.row(WindowColor::Sdr),false,latency).unwrap());
            *held=None;
            let result=configure(candidate);
            if request(if result.is_ok(){1}else{2})==4 {*setup=candidate;}
            result
        },
        _=>unreachable!()
    }''')
    s=body(s,'acquire(','''
    use wgpu::CurrentSurfaceTexture as Got;
    let w=&self.windows[&id];
    let got=w.surface.get_current_texture();
    let tag=match got { Got::Success(_)=>0,Got::Suboptimal(_)=>1,Got::Outdated=>2,Got::Timeout=>3,Got::Occluded=>4,Got::Lost=>5,_=>6 };
    match k::wg_acquire(tag,self.device_lost()).unwrap(){
        0=>match got{Got::Success(t)|Got::Suboptimal(t)=>Ok(t),_=>unreachable!()},
        1=>{let _=self.configure(&w.surface,w.setup,self.surfaces[&id].1);Err((Presented::Again,None))},
        2=>Err((Presented::Again,None)),
        3=>Err((Presented::Lost,None)),
        4=>Err((Presented::Device,None)),
        _=>Err((Presented::Again,Some(format!("{got:?}"))))
    }''')
    s=body(s,'acquire_window(','''
        let w=self.windows.get(&id);
        match k::wg_window_image(true,self.device_lost(),w.is_some(),w.is_some_and(|v|v.held.is_some())).unwrap(){
            0=>Ok(()),1=>Err((Presented::Device,None)),
            2=>{let image=self.acquire(id)?;self.windows.get_mut(&id).expect("a window just read").held=Some(image);Ok(())}
            _=>unreachable!()
        }''')
    a=s.index('        let Some(window)',s.index('    pub(crate) fn present_window('))
    b=s.index('        let window = self.windows.get_mut',a)
    s=s[:a]+'''        let w=self.windows.get_mut(&id);
        let current=match k::wg_window_image(false,false,w.is_some(),w.as_ref().is_some_and(|v|v.held.is_some())).unwrap(){
            0=>return Presentation::NotReported,
            2=>self.acquire(id),
            3=>Ok(w.unwrap().held.take().unwrap()),
            _=>unreachable!()
        };
'''+s[b:]
    a=s.index('        let mut setups = vec![];',s.index('    pub(crate) fn hand_windows('))
    b=s.index('        for (id, color) in &self.window_colors',a)
    s=s[:a]+'''        let ids:Vec<_>=self.windows.keys().copied().collect();
        let mut rows=vec![k::WgWindowRow::default();ids.len()];
        let mut cursor=[0;3];
        let mut candidate=k::WgWindowRow::default();
        let mut done=0;
        let mut error=None;
        loop {
            let action=k::wg_transfer(&mut cursor,&mut rows,done,&candidate).unwrap();
            done=0;
            match action{
                0=>break,
                1=>{
                    let id=ids[cursor[2] as usize];
                    let window=self.windows.get_mut(&id).unwrap();
                    window.held=None;
                    let result=next.setup(&window.surface,window.color,window.setup.latency)
                        .and_then(|setup|next.configure(&window.surface,setup,self.surfaces[&id].1).map(|()|setup));
                    match result{Ok(setup)=>{candidate=setup.row(window.color);done=1},Err(e)=>{error=Some(e);done=2}}
                }
                2=>{
                    let id=ids[cursor[2] as usize];
                    let row=rows[cursor[2] as usize];
                    let color=[WindowColor::Sdr,WindowColor::Hdr][row.color as usize];
                    let setup=Setup::project(row);
                    let surface=self.windows.remove(&id).expect("a window just configured").surface;
                    let window=next.window(surface,color,setup);
                    next.window_colors.insert(id,color);
                    next.window_latencies.insert(id,setup.latency);
                    next.windows.insert(id,window);
                }
                3=>return Err(error.unwrap()),
                _=>unreachable!()
            }
        }
'''+s[b:]
    s=replace(s, 'impl Setup {', (here/'window.rs').read_text()+'impl Setup {')
    p.write_text(s)
    p=src/'execute.rs'
    s=body(p.read_text(),'ticks_to_nanos(','''
    let call=|presence|crate::k::wg_ticks(start,end,period_ns.to_bits(),presence).unwrap();
    (call(true)!=0).then(||call(false))''')
    a=s.index('        let count = pass_count.min')
    b=s.index('        let set = raw.',a)
    s=s[:a]+'''        let layout=crate::k::wg_query_layout(pass_count,MAX_TIMESTAMP_PASSES as u32).unwrap();
        let bytes=layout as u32 as u64;
        let count=bytes/16;
'''+s[b:]
    s=replace(s,'count: count * 2,','count: (layout>>32) as u32,')
    s=replace(s,'let query_count = (self.passes.len() as u32) * 2;', '''let layout=crate::k::wg_query_layout(self.passes.len() as u32,MAX_TIMESTAMP_PASSES as u32).unwrap();
        let query_count=(layout>>32) as u32;''')
    s=replace(s,'u64::from(query_count) * 8,','layout as u32 as u64,')
    a=s.index('                        let base = slot * 16;')
    b=s.index('                        tx.send(',a)
    s=s[:a]+'''                        let mut result=[0];
                        let nanos=crate::k::wg_timestamp(&data,slot as u32,period_ns.to_bits(),&mut result).unwrap().then_some(result[0]);
'''+s[b:]
    s=replace(s,'nanos: ticks_to_nanos(start, end, period_ns),','nanos,')
    s=body(s,'position(','''
    let p=crate::k::wg_position(source.as_bytes(),at.offset,at.length,at.line_number,at.line_position).unwrap();
    (p!=0).then_some(((p>>32) as usize,p as u32 as usize))''')
    s=body(s,'diagnostic(','''
        let error=info.messages.iter().find(|m|crate::k::wg_error_span(
            m.message.as_bytes(),m.message_type==wgpu::CompilationMessageType::Error).unwrap()!=0)?;
        let location=error.location.and_then(|at|position(source,at))
            .map_or(0,|(l,c)|((l as u64)<<32)|c as u64);
        let label=origin(source);
        let (name,prelude)=label.unwrap_or(("",0));
        let write=|dst:&mut [u8]|crate::k::wg_diagnostic(index,source.as_bytes(),error.message.as_bytes(),
            name.as_bytes(),label.is_some(),prelude as u64,location,dst).unwrap() as usize;
        let mut dst=vec![0;write(&mut [])];
        assert_eq!(write(&mut dst),dst.len());
        Some(String::from_utf8(dst).unwrap())''')
    s=replace(s,'''mip_level_count: match &frame.commands[index] {
                        CreateMipTexture(_, _, levels) => *levels,
                        _ => 1,
                    },''','''mip_level_count: {
                        let levels=match &frame.commands[index]{CreateMipTexture(_,_,n)=>Some(*n),_=>None};
                        crate::k::wg_mip(levels.is_some(),true,levels.unwrap_or_default()).unwrap()
                    },''')
    s=replace(s,'''mip_level: match &frame.commands[index] {
                            WriteTextureMip(_, _, _, _, _, mip) => *mip,
                            _ => 0,
                        },''','''mip_level: {
                            let mip=match &frame.commands[index]{WriteTextureMip(_,_,_,_,_,n)=>Some(*n),_=>None};
                            crate::k::wg_mip(mip.is_some(),false,mip.unwrap_or_default()).unwrap()
                        },''')
    s=replace(s,'let layer = if self.seed_layers == 1 { &0 } else { layer };','''let seed=self.seed_layers;
                #[cfg(not(debug_assertions))] let seed=0;
                let layer=&crate::k::wg_write_layer(*layer,seed).unwrap();''')
    s=replace(s,'if d.format == Format::Depth32Float {','if crate::k::wg_depth_copy(d.format as u32).unwrap(){')
    s=replace(s,'''bias: wgpu::DepthBiasState {
                constant: if zero_bias { 0 } else { s.bias_constant },
                slope_scale: if zero_bias { 0.0 } else { s.bias_slope.value() },
                clamp: 0.0,
            },''','''bias: {
                let pair=crate::k::wg_bias(s.bias_constant as u32,s.bias_slope.value().to_bits(),zero_bias).unwrap();
                wgpu::DepthBiasState{constant:(pair>>32) as i32,slope_scale:f32::from_bits(pair as u32),clamp:0.0}
            },''')
    s=replace(s,'d.layers.max(1)','crate::k::wg_layers(d.layers).unwrap()')
    s=replace(s,'''let dimension = (d.layers > 0).then_some(wgpu::TextureViewDimension::D2Array);
                #[cfg(debug_assertions)]
                let dimension = dimension.filter(|_| self.seed_layers != 2);''','''#[cfg(debug_assertions)] let seed=self.seed_layers;
                #[cfg(not(debug_assertions))] let seed=0;
                let dimension=crate::k::wg_array(d.layers,seed).unwrap().then_some(wgpu::TextureViewDimension::D2Array);''')
    s=replace(s,'let (bw, bh) = d.format.block_size();','let extent=|n|crate::k::wg_extent(d.format as u32,n).unwrap() as u32;')
    s=replace(s,'r.width.next_multiple_of(bw)','extent(r.width)')
    s=replace(s,'r.height.next_multiple_of(bh)','extent(r.height)')
    s=replace(s,'d.format.row_bytes(r.width) * u64::from(block_rows)','crate::k::wg_texture_bytes(d.format as u32,r.width,r.height).unwrap()')
    s=replace(s,'let pitch = row.div_ceil(256) * 256;', 'let pitch=crate::k::wg_pitch(d.size.width,d.format as u32).unwrap() as u32;')
    s=replace(s,'''let bytes = data
                        .chunks_exact(pitch as usize)
                        .flat_map(|r| r[..row as usize].iter().copied())
                        .collect();''','''let mut bytes=vec![0;row as usize*desc.size.height as usize];
                    assert!(crate::k::wg_unpad(&data,&mut bytes,row,pitch).unwrap());''')
    p.write_text(s)
    copy(here/'upload.rs',src)
    for name in ['lib','submit']:
        p=src/(name+'.rs')
        s=p.read_text()
        for stat,slot in [('allocations',4),('encoders',5),('submissions',5),('written',6)]:
            s=s.replace('self.uploads.stats.'+stat,f'self.uploads.counter({slot})')
        for option,flag in enumerate(['excess','unpacked','keep_all']):
            s=s.replace('self.uploads.stats.'+flag+' = enabled;',f'self.uploads.seed({option},enabled);')
        p.write_text(s)
    from .session import session
    session(src)
    from .submit import submit
    submit(src)
    copy(here/'store.rs',src)
    p=src/'lib.rs'
    s=replace(p.read_text(),'collections::{BTreeMap, VecDeque}', 'collections::VecDeque')
    s=s.replace('BTreeMap','store::Store')
    p.write_text(s+'\nmod store;\n')
    p=src/'submit.rs'
    p.write_text(replace(p.read_text(),'BTreeMap::new()', 'crate::store::Store::new()'))
    p=src/'execute.rs'
    p.write_text(replace(p.read_text(),'std::collections::BTreeMap','crate::store::Store'))
    p=src/'window.rs'
    s=p.read_text()
    for name,var in [('window_colors','color'),('window_latencies','latency')]:
        s=replace(s,'in &self.'+name+' {','in self.'+name+'.iter() {')
        s=replace(s,f'next.{name}.entry(*id).or_insert(*{var});',f'if k::wg_preference(next.{name}.contains_key(id)).unwrap(){{next.{name}.insert(*id,*{var});}}')
    p.write_text(s)
