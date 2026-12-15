patch('encoding.rs',{
'fn encode_id(':'''    let v = laser_k::idp_encode_id(id).unwrap();
    match v >> 32 {
        0 => Ok((v as u32).to_le_bytes()),
        1 => Err(IdError::ZeroId),
        2 => Err(IdError::IdOverflow(v as u32)),
        _ => unreachable!(),
    }''',
'fn decode_id(':'''    let v = laser_k::idp_decode_id(u32::from_le_bytes(rgba)).unwrap();
    match v >> 32 {
        0 => Ok((v != 0).then_some(v as u32)),
        3 => Err(IdError::CorruptBackgroundAlpha),
        4 => Err(IdError::CorruptAlpha { id: v as u32 & 0xffffff, alpha: (v >> 24) as u8 }),
        5 => Err(IdError::WhiteSentinel),
        _ => unreachable!(),
    }'''})
for module,end in [('table','#[derive(Clone, Debug)]\nstruct Range'),('buffer','impl IdBuffer {')]:
    path=module+'.rs'
    prefix=(base/'src'/path).read_text().split(end)[0]
    (target/'src'/path).write_text(prefix+Path('oracle/adapter',path).read_text())
geometry=(base/'src/geometry.rs').read_text()
geometry=geometry[:geometry.index('    let mut target_pixels')]+'''    frontmost.masked(table,target,&target_mask)
}
'''
(target/'src/geometry.rs').write_text(geometry)
geometry=geometry[:geometry.index('impl IdAlphaMask')]+geometry[geometry.index('/// One indexed mesh'):]
geometry=geometry[:geometry.index('impl IdScene')]+'''
fn arguments(item:&IdDrawItem)->(Vec<f32>,laser_k::IdpMask,&[u8]){
    let vertices=item.vertices.iter().flat_map(|v|v.position.into_iter().chain(v.uv)).collect();
    let (mask,alpha)=item.alpha_mask.as_ref().map_or((Default::default(),&[][..]),|m|
        (laser_k::IdpMask{w:m.width,h:m.height,cutoff:m.cutoff.into()},m.alpha.as_slice()));
    (vertices,mask,alpha)
}
impl IdScene {
    pub fn validate(&self)->Result<(),IdError>{
        if self.width==0 || self.height==0 {return Err(IdError::InvalidDimensions{width:self.width,height:self.height})}
        for item in &self.items {
            let (v,mask,alpha)=arguments(item);
            let code=laser_k::idp_validate(item.id,&v,item.mvp.as_flattened(),&item.indices,mask,alpha.len() as u64,usize::MAX as u64,item.alpha_mask.is_some()).unwrap();
            let why=match code {
                0=>continue,
                1=>return Err(IdError::ZeroId),
                2=>return Err(IdError::IdOverflow(item.id)),
                3=>"triangle index count must be a multiple of 3",
                4=>"triangle index out of vertex bounds",
                5=>"vertex coordinates must be finite",
                6=>"MVP matrix entries must be finite",
                7=>"alpha mask dimensions must be positive",
                8=>"alpha mask dimensions overflow",
                9=>"alpha mask byte length mismatch",
                _=>unreachable!(),
            };
            return Err(IdError::InvalidGeometry(why));
        }
        Ok(())
    }
}
'''+geometry[geometry.index('/// Portable WGSL'):]
geometry=geometry[:geometry.index('        let rgba = encode_id')]+'''        let mut words=[0u32;24];
        let matrix=item.mvp.as_flattened().iter().map(|x|x.to_bits()).collect::<Vec<_>>();
        let cutoff=item.alpha_mask.as_ref().map_or(0,|m|m.cutoff as u32);
        laser_k::idp_uniform(&matrix,item.id,cutoff,&mut words).unwrap();
        let uniform_bytes:Vec<u8>=words.into_iter().flat_map(u32::to_le_bytes).collect();
'''+geometry[geometry.index('        let ub = Handle'):]
geometry=geometry[:geometry.index('fn transform_point')]+'''
fn rasterize_items(width:u32,height:u32,items:&[&IdDrawItem],_:bool)->Result<IdBuffer,IdError>{
    let n=(width as usize).checked_mul(height as usize).ok_or(IdError::InvalidDimensions{width,height})?;
    let mut rgba=vec![0;n*4];
    let mut depth=vec![0.0;n];
    for item in items{
        let (v,mask,alpha)=arguments(item);
        laser_k::idp_rasterize_geometry_id(width,height,item.id,&v,item.mvp.as_flattened(),&item.indices,mask,alpha,&mut depth,&mut rgba).unwrap();
    }
    IdBuffer::from_rgba8(width,height,rgba)
}
'''+geometry[geometry.index('pub fn rasterize_geometry_id'): ]
(target/'src/geometry.rs').write_text(geometry)
gpu=(base/'src/gpu_frame.rs').read_text()
gpu=gpu[:gpu.index('    let mut commands')]+'''    let mut tags=vec![0;5+draw_commands.len()];
    laser_k::idp_build_id_readback_frame(draw_commands.len().try_into().unwrap(),&mut tags).unwrap();
    let mut draws=draw_commands.into_iter();
    let mut begin=Some(pass);
    let commands=tags.into_iter().map(|tag| match tag{
        0=>Command::CreateTexture(spec.texture,desc.clone()),
        1=>Command::CreateTextureView(spec.view,spec.texture),
        2=>Command::BeginRenderPass(begin.take().unwrap()),
        3=>draws.next().unwrap(),
        4=>Command::EndRenderPass,
        5=>Command::ReadTexture{texture:spec.texture,into:spec.readback_id},
        _=>unreachable!()
    }).collect();
    Frame{commands,bytes}
}
'''
(target/'src/gpu_frame.rs').write_text(gpu)
