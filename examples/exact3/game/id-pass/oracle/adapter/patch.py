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
    prefix=prefix.replace('use exact_game_data::KeyMap;', '').replace('use exact_game_data::{shared_sort_by, OrderedMap};','').replace('decode_id, IdError','IdError').replace('IdError, MAX_OBJECT_ID','IdError')
    if module=='buffer':
        prefix=replace(prefix,'fn matches(','''        let (kind,a,b,key)=match *self {
            Self::Entity(e)=>(0,e.index,e.generation,&[][..]),
            Self::Instance{scope,key}=>(1,scope.0,scope.1,key)
        };
        let (other,x,y,bytes)=crate::table::owner_parts(owner);
        k::idp_matches(kind,a,b,key,other,x,y,bytes).unwrap()''')
    (target/'src'/path).write_text(prefix+Path('oracle/adapter',path).read_text())
geometry=(base/'src/geometry.rs').read_text()
geometry=geometry[:geometry.index('    let mut target_pixels')]+'''    frontmost.masked(table,target,&target_mask)
}
'''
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
geometry=geometry.replace('use exact_game_core::Owner;', '').replace('use exact_game_data::{shared_sort_by, OrderedMap};','').replace('decode_id, encode_id, IdError','IdError')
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
# Retain the upstream typed descriptors at the device boundary, each as
# one match arm. K selects every arm, handle, buffer size and byte range.
original=(base/'src/geometry.rs').read_text()
def command(text,offset):
    a=text.index('commands.push(',offset)+len('commands.push(')
    b=a
    depth=1
    while depth:
        depth+=(text[b]=='(')-(text[b]==')')
        b+=1
    return text[a:b-1],b
arms=[]
for names,start in [(range(1,9),'let size = Size'),(range(10,13),'commands.push(Command::CreateBindGroupLayout'),(range(23,27),'commands.push(Command::BeginRenderPass'),(range(31,33),'commands.push(Command::EndRenderPass')]:
    pos=original.index(start)
    for tag in names:
        expr,pos=command(original,pos)
        if tag==23:expr='{slot=0;'+expr.replace('reads: read_textures','reads: std::mem::take(&mut read_textures)')+'}'
        arms.append(f'{tag}=>{expr},')
frame=Path('oracle/adapter/frame.rs').read_text().replace('STATIC_COMMANDS','\n'.join(arms))
geometry=replace(geometry,'pub fn build_geometry_id_frame_with_shader(',frame)
geometry=replace(geometry,'pub fn geometry_id_selection(','''
    let mut name=[0;16];
    let mut words=vec![0;3];
    let n=laser_k::idp_geometry_id_selection(&mut name,&mut words).unwrap();
    Selection{name:std::str::from_utf8(&name[..n as usize]).unwrap().into(),words}
''')
geometry=replace(geometry,'pub fn geometry_id_vertex_layouts(','''
    let mut layout=[0;7];
    let n=laser_k::idp_geometry_id_vertex_layouts(&mut layout).unwrap();
    let attributes=layout[1..].chunks_exact(3).take(n as usize).map(|a|VertexAttribute{
        format:match a[0]{3=>VertexFormat::Float32x3,2=>VertexFormat::Float32x2,_=>unreachable!()},
        offset:a[1].into(),location:a[2]}).collect();
    vec![vec![VertexLayout{stride:layout[0].into(),step:VertexStep::Vertex,attributes}]]
''')
geometry=geometry[:geometry.index('fn push_bytes')]+geometry[geometry.index('/// Deterministic'): ]
geometry=geometry.replace('use exact_game_core::Owner;', '').replace('use exact_game_data::{shared_sort_by, OrderedMap};','').replace('decode_id, encode_id, IdError','IdError')
(target/'src/geometry.rs').write_text(geometry)
