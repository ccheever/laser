from .install import body,replace

def surfaces(src):
    p=src/'surfaces.rs'
    s=p.read_text()
    s=body(s,'surface_edit(','''
        let code=k::wg_surface_edit(self.staged.is_some(), self.state[7]!=0,
            self.surfaces.contains_key(&id),attached).unwrap();
        match code {0=>Ok(()),_=>Err(reason(code,id.0,""))}''')
    s=body(s,'canvas_step<','''
        let tag=match &got{CanvasGot::Success(_)=>0,CanvasGot::Suboptimal(_)=>1,
            CanvasGot::Outdated=>2,CanvasGot::Other(_)=>3};
        match k::wg_canvas(tag).unwrap(){
            0=>match got {CanvasGot::Success(t)|CanvasGot::Suboptimal(t)=>CanvasStep::Draw(t),_=>unreachable!()},
            1=>{reconfigure();CanvasStep::Skip(Presentation::PresentSkipped,None)},
            2=>{let CanvasGot::Other(name)=got else{unreachable!()};
                CanvasStep::Skip(Presentation::PresentSkipped,Some(reason(4,0,&name)))},
            _=>unreachable!()
        }''')
    s=body(s,'detach(','''
        self.surface_edit(surface,true)?;
        let actions=k::wg_target(2,cfg!(target_arch="wasm32"),0).unwrap();
        #[cfg(not(target_arch="wasm32"))]
        if actions&16!=0{
            self.windows.remove(&surface);
            self.window_colors.remove(&surface);
            self.window_latencies.remove(&surface);
        }
        if actions&32!=0{
            self.surfaces.remove(&surface);
            self.table.detach(surface);
        }
        Ok(())''')
    s=body(s,'attach(','''
        self.surface_edit(surface,false)?;
        match k::wg_target(0,false,0).unwrap(){
            4=>{
                let mut slot=(target,size);
                match receipt(&mut slot,0,target,size){
                    1=>{self.surfaces.insert(surface,slot);self.table.attach(surface);Ok(())}
                    _=>unreachable!()
                }
            }
            _=>unreachable!()
        }''')
    s=body(s,'resize(','''
        self.surface_edit(surface,true)?;
        let result=match k::wg_target(1,false,0).unwrap(){
            2=>self.configure_window(surface,size),_=>unreachable!()
        };
        match k::wg_target(1,false,if result.is_ok(){2}else{3}).unwrap(){
            8=>{
                let slot=self.surfaces.get_mut(&surface).expect("attached surface");
                assert_eq!(receipt(slot,1,Handle::new(0,0),size),0);
            }
            0=>(), _=>unreachable!()
        }
        result''')
    s=body(s,'present_surface(','''
        let slot=self.surfaces.get_mut(&surface).expect("validated surface");
        match receipt(slot,2,texture,Size{width:0,height:0}){
            2=>self.present_window(surface,texture), _=>unreachable!()
        }''')
    s+='''
#[cfg(not(target_arch="wasm32"))]
fn receipt(slot:&mut (Target,Size),op:u32,t:Target,size:Size)->u32{
    let mut words=[slot.0.index,slot.0.generation,slot.1.width,slot.1.height];
    let request=k::wg_receipt(&mut words,op,t.index,t.generation,size.width,size.height).unwrap();
    *slot=(Handle::new(words[0],words[1]),Size{width:words[2],height:words[3]});
    request
}
pub(crate) fn reason(code:u32,id:u32,name:&str)->String {
    let write=|dst:&mut [u8]| k::wg_surface_reason(code,id,name.as_bytes(),dst).unwrap() as usize;
    let mut bytes=vec![0;write(&mut [])];
    assert_eq!(write(&mut bytes),bytes.len());
    String::from_utf8(bytes).unwrap()
}
'''
    p.write_text(s)
    p=src/'browser.rs'
    s=body(p.read_text(),'configure(','''
        let limit=self.raw.limits().max_texture_dimension_2d;
        let step=|done|k::wg_config_canvas(size.width,size.height,limit,done).unwrap();
        match step(0) {
            1=>(),code=>return Err(surfaces::reason(code,0,""))
        }
        let scope=self.raw.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&self.raw,&canvas_config(size));
        let error=scope.pop().await;
        match step(if error.is_some(){2}else{1}) {
            0=>Ok(()),code=>Err(surfaces::reason(code,0,&error.unwrap().to_string()))
        }''')
    s=replace(s,'format!("canvas refused: {e}; fix: provide an unused WebGPU canvas")','surfaces::reason(5,0,&e.to_string())')
    s=body(s,'canvas_config(','''
    use wgpu::{CompositeAlphaMode as A,PresentMode as P,SurfaceColorSpace as C,TextureFormat as F};
    let row=k::wg_canvas_descriptor(size.width,size.height).unwrap();
    wgpu::SurfaceConfiguration{
        usage:wgpu::TextureUsages::from_bits_retain(row.usage),
        format:[F::Rgba8Unorm,F::Bgra8Unorm][row.format as usize],
        width:row.width,height:row.height,
        present_mode:[P::Fifo,P::Mailbox][row.mode as usize],
        desired_maximum_frame_latency:row.latency,
        alpha_mode:[A::Auto,A::Opaque][row.alpha as usize],
        view_formats:vec![],
        color_space:[C::Auto,C::ExtendedSrgbLinear][row.space as usize],
    }''')
    s=replace(s,'let got = surfaces::CanvasGot::of(surface.get_current_texture());','let got=match k::wg_canvas_present(false,false,false,false).unwrap(){0=>surfaces::CanvasGot::of(surface.get_current_texture()),_=>unreachable!()};')
    s=replace(s,'surfaces::CanvasStep::Draw(t) => t,','surfaces::CanvasStep::Draw(t)=>match k::wg_canvas_present(true,true,false,false).unwrap(){1=>t,_=>unreachable!()},')
    s=replace(s,'if let Some(reason) = fault {','if k::wg_canvas_present(true,false,fault.is_some(),false).unwrap()==4 {let reason=fault.unwrap();')
    s=replace(s,'self.queue.present(current);','match k::wg_canvas_present(true,true,false,true).unwrap(){2=>self.queue.present(current),_=>unreachable!()};')
    s=replace(s,'let instance = wgpu::Instance::new','assert_eq!(k::wg_target(0,true,0).unwrap(),1);\n        let instance = wgpu::Instance::new')
    s=replace(s,'self.configure(&surface, size).await?;', '''let result=match k::wg_target(0,true,1).unwrap(){
            2=>self.configure(&surface,size).await, _=>unreachable!()
        };
        match k::wg_target(0,true,if result.is_ok(){2}else{3}).unwrap(){
            4=>(),0=>return result,_=>unreachable!()
        }''')
    s=replace(s,'self.configure(&self.surfaces[&id].0, size).await?;', '''let result=match k::wg_target(1,true,0).unwrap(){
            2=>self.configure(&self.surfaces[&id].0,size).await,_=>unreachable!()
        };
        match k::wg_target(1,true,if result.is_ok(){2}else{3}).unwrap(){
            8=>(),0=>return result,_=>unreachable!()
        }''')
    p.write_text(s)
