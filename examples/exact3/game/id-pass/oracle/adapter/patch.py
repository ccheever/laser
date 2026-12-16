patch('encoding.rs',{
'fn encode_id(': '    compact(laser_k::idp_encode_id(id).unwrap()).map(u32::to_le_bytes)',
'fn decode_id(': '    compact(laser_k::idp_decode_id(u32::from_le_bytes(rgba)).unwrap()).map(|id|(id!=0).then_some(id))'})
with (target/'src/encoding.rs').open('a') as f:
    f.write(Path('oracle/adapter/error.rs').read_text())
for module,end in [('table','#[derive(Clone, Debug)]\nstruct Range'),('buffer','impl IdBuffer {')]:
    path=module+'.rs'
    prefix=(base/'src'/path).read_text().split(end)[0]
    prefix=prefix.replace('use exact_game_data::KeyMap;', '').replace('use exact_game_data::{shared_sort_by, OrderedMap};','').replace('decode_id, IdError','IdError').replace('IdError, MAX_OBJECT_ID','IdError')
    if module=='buffer':
        prefix=prefix.replace('    width: u32,\n    height: u32,\n    rgba: Vec<u8>,','    image:k::IdpImage,\n    rgba: Vec<u8>,')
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
        crate::encoding::value(laser_k::idp_scene_dimensions(self.width,self.height).unwrap(),"",&[])?;
        for item in &self.items {
            if item.vertices.len()>u32::MAX as usize/5 || item.indices.len()>u32::MAX as usize {
                return Err(IdError::InvalidGeometry("mesh exceeds the K slice limit"));
            }
            let (v,mask,alpha)=arguments(item);
            let code=laser_k::idp_validate(item.id,&v,item.mvp.as_flattened(),&item.indices,mask,alpha.len() as u64,usize::MAX as u64,item.alpha_mask.is_some()).unwrap();
            crate::encoding::value(laser_k::idp_scene_error(code,item.id).unwrap(),"",&[])?;
        }
        Ok(())
    }
}
'''+geometry[geometry.index('/// Portable WGSL'):]
geometry=geometry[:geometry.index('fn transform_point')]+'''
fn rasterize_items(width:u32,height:u32,items:&[&IdDrawItem],_:bool)->Result<IdBuffer,IdError>{
    let size=laser_k::idp_size(width,height,0,0,u32::MAX.into(),false).unwrap();
    if size.status==1 {return Err(IdError::InvalidDimensions{width,height});}
    let n=laser_k::idp_pixels(width,height).unwrap() as usize;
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
patch('gpu_frame.rs',{'pub fn build_id_readback_frame(':Path('oracle/adapter/gpu.rs').read_text()})
frame=Path('oracle/adapter/frame.rs').read_text()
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
geometry=replace(geometry,'pub fn audit_geometry_visibility(','''    scene.validate()?;
    let [w,h]=frontmost.dimensions();
    crate::encoding::value(laser_k::idp_view_error(w,h,scene.width,scene.height).unwrap(),"",&[])?;
    let ids=scene.items.iter().map(|item|item.id).collect::<Vec<_>>();
    let mut slots=vec![0;ids.len()];
    let (kind,a,b,key)=match target {
        OwnerRef::Entity(e)=>(0,e.index,e.generation,&[][..]),
        OwnerRef::Instance{scope,key}=>(1,scope.0,scope.1,key)
    };
    let n=laser_k::idp_target(&ids,&table.rows,&table.index,&table.keys,kind,a,b,key,&mut slots).unwrap();
    if n==0 {return Ok(ExactVisibility::AbsentFromReport);}
    let targets=slots[..n as usize].iter().map(|i|&scene.items[*i as usize]).collect::<Vec<_>>();
    let mask=rasterize_items(w,h,&targets,true)?;
    frontmost.masked(table,target,&mask)''')
(target/'src/geometry.rs').write_text(geometry)
# Keep the original public reexports. Compare by defining module as
# well as symbol so a wrong forwarding path cannot pass.
facade=(target/'src/lib.rs').read_text()
assert facade==(base/'src/lib.rs').read_text()
actual=sorted(module+'::'+name for module,group in re.findall(r'pub use (\w+)::\{([^}]+)\};',facade)
              for name in re.findall(r'\w+',group))
assert actual==Path('oracle/adapter/exports.txt').read_text().splitlines()
