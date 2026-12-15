def patch(src):
    path=src/'layers.rs'
    s=path.read_text()
    s=s[:s.index('fn layer_kinds(')]+'''
fn layer_kinds(source:String,hook:Option<LayerKinds>)->String{
    match hook{Some(h)=>h(source),None=>layer_patch(source,false)}
}
#[cfg(not(exact_baked_shaders))]
fn particle_layer_kinds(source:String)->String{layer_patch(source,true)}
#[cfg(not(exact_baked_shaders))]
fn layer_patch(source:String,hook:bool)->String{
    let mut dst=vec![0;source.len()+512];
    loop{
        let n=crate::g2::g2_layer_shader(source.as_bytes(),hook,&mut dst).unwrap();
        assert_ne!(n,u32::MAX);
        if n as usize<=dst.len(){dst.truncate(n as usize);return String::from_utf8(dst).unwrap();}
        dst.resize(n as usize,0);
    }
}
'''+s[s.index('#[cfg(all(test, not(exact_baked_shaders)))]'):]
    path.write_text(s)
    path=src/'particles.rs'
    s=path.read_text()
    s=s[:s.index('if !REGIONS && matches!')]+'''
            let (kind,world)=match row.definition{
                Definition::Particle(e)=>(0,e.world),
                Definition::Trail(_)=>(1,false),
                Definition::Framed(e,_)=>(2,e.world),
            };
            match crate::g2::g2_install(kind,self.atlas.grid[0],self.atlas.grid[1],REGIONS,world,&mut bytes).unwrap(){
                0=>payloads.extend_from_slice(bytes.as_chunks::<48>().0),
                1=>refusal::particle("FX12",row.name,"content.regions","declare the regions capability"),
                2=>refusal::particle("FX12",row.name,"space","the next particle lane draws it; use local space here"),
                _=>unreachable!()
            }
        }
'''+s[s.index('        let files = REGIONS'):]
    path.write_text(s)
    path=src/'text.rs'
    s=path.read_text()
    s=s[:s.index('if string.len() > TEXT_BYTES')]+'''
        let mut bytes=[0;TEXT_BYTES];
        match crate::g2::g2_inline(string.as_bytes(),&mut bytes).unwrap(){
            0=>(),280=>crate::refusal::text_length(string.len(),TEXT_BYTES),_=>unreachable!()
        }
'''+s[s.index('        Self {\n            bytes,'):]
    path.write_text(s)
