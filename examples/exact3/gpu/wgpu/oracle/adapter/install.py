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
    p=src/'surfaces.rs'
    s=body(p.read_text(),'surface_edit(','''
    match k::wg_surface_edit(self.staged.is_some(), !self.waiting.is_empty(),self.surfaces.contains_key(&id),attached).unwrap(){
        0=>Ok(()),
        1=>Err("surface busy; fix: poll staged submissions before changing attachments".into()),
        2=>Err(format!("surface {} is not attached; fix: attach it first",id.0)),
        3=>Err(format!("surface {} is already attached; fix: detach it first",id.0)),
        _=>unreachable!(),
    }''')
    s=body(s,'canvas_step<','''
    let tag=match &got{CanvasGot::Success(_)=>0,CanvasGot::Suboptimal(_)=>1,CanvasGot::Outdated=>2,CanvasGot::Other(_)=>3};
    match k::wg_canvas(tag).unwrap(){
        0=>match got {CanvasGot::Success(t)|CanvasGot::Suboptimal(t)=>CanvasStep::Draw(t),_=>unreachable!()},
        1=>{reconfigure();CanvasStep::Skip(Presentation::PresentSkipped,None)},
        2=>{let CanvasGot::Other(name)=got else{unreachable!()};
            CanvasStep::Skip(Presentation::PresentSkipped,Some(format!("canvas acquire: {name}; fix: recover or resize the canvas")))},
        _=>unreachable!()
    }''')
    p.write_text(s)
    p=src/'browser.rs'
    p.write_text(replace(p.read_text(),'size.width == 0 || size.height == 0 || size.width > limit || size.height > limit','!k::wg_canvas_size(size.width,size.height,limit).unwrap()'))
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
    s=body(s,'give_back<','''let again=k::wg_give_back(held.is_some(),reclaims).unwrap();drop(held);if again {configure()}else{Ok(())}''')
    s=body(s,'arm_read<','''
    let request=|done|k::wg_arm(setup.usage.contains(wgpu::TextureUsages::COPY_SRC),done).unwrap();
    let mut candidate=*setup;
    candidate.usage|=wgpu::TextureUsages::COPY_SRC;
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
            let candidate=Setup{latency,..*setup};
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
    p.write_text(s)
    p=src/'execute.rs'
    s=body(p.read_text(),'ticks_to_nanos(','''
    let call=|presence|crate::k::wg_ticks(start,end,period_ns.to_bits(),presence).unwrap();
    (call(true)!=0).then(||call(false))''')
    s=body(s,'position(','''
    let p=crate::k::wg_position(source.as_bytes(),at.offset,at.length,at.line_number,at.line_position).unwrap();
    (p!=0).then_some(((p>>32) as usize,p as u32 as usize))''')
    a=s.index('let start = (column - 1)')
    b=s.index('let mut chars =',a)
    s=s[:a]+'''let start=crate::k::wg_excerpt(column as u64,row.chars().count() as u64).unwrap() as usize;
        '''+s[b:]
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
        p.write_text(replace(s,'self.uploads.stats.','self.uploads.'))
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
    s=replace(p.read_text(),'in &mut self.windows {','in self.windows.iter_mut() {')
    for name,var in [('window_colors','color'),('window_latencies','latency')]:
        s=replace(s,'in &self.'+name+' {','in self.'+name+'.iter() {')
        s=replace(s,f'next.{name}.entry(*id).or_insert(*{var});',f'if !next.{name}.contains_key(id){{next.{name}.insert(*id,*{var});}}')
    p.write_text(s)
