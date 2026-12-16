// The generated store owns the two cursors. Grow only the loan named
// by K. These Vecs include unused capacity beyond the published prefix.
#[derive(Default)]
struct Catalog {
    state:k::GbStore,
    directory:Vec<k::GbEntry>,
    data:Vec<u8>,
}
impl Catalog {
    fn rows(&self)->&[k::GbEntry]{&self.directory[..self.state.count as usize]}
    fn item(&self,i:usize)->&[u8]{
        let r=self.rows()[i];
        &self.data[r.at as usize..(r.at+r.size) as usize]
    }
    fn intern(&mut self,group:u32,source:bool,item:&[u8])->Result<usize,String>{
        let mut key=None;
        if item.len()>u32::MAX as usize{return Err("catalog item exceeds K byte loan".into())}
        loop {
            let trailer=key.as_ref().map_or(&[][..],|k:&ShaderKey|&k.0[..]);
            let result=k::gb_intern(&mut self.state,&mut self.directory,&mut self.data,group,source,item,trailer).unwrap();
            match result>>32 {
                0=>return Ok(result as u32 as usize),
                1=>key=Some(shader_key(std::str::from_utf8(item).unwrap())?),
                2 if self.directory.len()==u32::MAX as usize=>return Err("catalog row loan exhausted".into()),
                3 if self.data.len()==u32::MAX as usize=>return Err("catalog byte loan exhausted".into()),
                2=>self.directory.resize(k::gb_growth(self.directory.len() as u32,1).unwrap() as usize,Default::default()),
                3=>self.data.resize(k::gb_growth(self.data.len() as u32,(item.len() as u32).saturating_add(32)).unwrap() as usize,0),
                _=>unreachable!()
            }
        }
    }
}

#[derive(Default)]
struct CaptureAccumulator {
    modules:Catalog,
    variants:Catalog,
    handles:Vec<u32>,
}
impl CaptureAccumulator {
    fn lookup(&self,handle:u32)->Option<usize>{
        let id=k::gb_lookup(&self.handles,handle).unwrap();
        (id!=u32::MAX).then_some(id as usize)
    }
    fn layout(&mut self,idx:usize,vertices:&[VertexLayout])->Result<(),String>{
        let mut wire=Vec::new();
        for v in vertices {
            wire.extend(v.stride.to_le_bytes());
            wire.push(v.step as u8);
            wire.extend((v.attributes.len() as u32).to_le_bytes());
            for a in &v.attributes {
                wire.push(a.format as u8);
                wire.extend(a.offset.to_le_bytes());
                wire.extend(a.location.to_le_bytes());
            }
        }
        self.variants.intern(idx as u32,false,&wire)?;
        Ok(())
    }
    fn materialize(&self,i:usize,key:ShaderKey)->CapturedModule{
        use exact_gpu_device::{VertexAttribute,VertexFormat::*,VertexStep};
        fn take<'a,const N:usize>(w:&mut &'a [u8])->&'a [u8;N]{
            let (item,rest)=w.split_first_chunk().unwrap();
            *w=rest;
            item
        }
        let wgsl=std::str::from_utf8(self.modules.item(i)).unwrap().to_owned();
        let mut layouts=Vec::new();
        let rows=self.variants.rows();
        let mut start=0;
        loop{
            let next=k::gb_next_layout(rows,i as u32,start).unwrap();
            if next as usize==rows.len(){break}
            start=next+1;
            let mut wire=self.variants.item(next as usize);
            let mut vertices=Vec::new();
            while !wire.is_empty(){
                let stride=u64::from_le_bytes(*take(&mut wire));
                let step=[VertexStep::Vertex,VertexStep::Instance][take::<1>(&mut wire)[0] as usize];
                let count=u32::from_le_bytes(*take(&mut wire));
                let mut attributes=Vec::new();
                for _ in 0..count {
                    let format=[Float32,Float32x2,Float32x3,Float32x4,Uint32,Unorm8x4][take::<1>(&mut wire)[0] as usize];
                    let offset=u64::from_le_bytes(*take(&mut wire));
                    let location=u32::from_le_bytes(*take(&mut wire));
                    attributes.push(VertexAttribute{format,offset,location});
                }
                vertices.push(VertexLayout{stride,step,attributes});
            }
            layouts.push(vertices);
        }
        CapturedModule{key,wgsl,layouts}
    }
