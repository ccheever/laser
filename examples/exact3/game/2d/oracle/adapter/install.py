from pathlib import Path
def patch(src):
    path=src/'layers.rs'
    s=path.read_text()
    a=s.index('    fn patch_shader(&self, source: String, hook: Option<LayerKinds>) -> String {')
    s=s[:a]+Path(__file__).with_name('layer_wgsl.rs').read_text()+s[s.index('    fn place(',a):]
    a=s.index('    /// Registers an array for each glyph picture')
    s=s[:a]+s[s.index('    /// Warns, once each',a):]
    s=s.replace('type LayerKinds = fn(String) -> String;', 'type LayerKinds = ();')
    s=s.replace('Some(particle_layer_kinds)', 'Some(())')
    s=s[:s.index('fn layer_kinds(')]+'''
fn layer_kinds(source:String,hook:Option<LayerKinds>)->String{
    layer_patch(source,hook.is_some(),0,[0,0],&[])
}
#[cfg(not(exact_baked_shaders))]
fn layer_patch(source:String,hook:bool,flags:u32,[aw,ah]:[u32;2],sizes:&[u32])->String{
    let mut dst=vec![0;source.len()+512];
    loop{
        let n=crate::g2::g2_layer_shader(source.as_bytes(),hook,flags,aw,ah,sizes,&mut dst).unwrap();
        assert_ne!(n,u32::MAX);
        if n as usize<=dst.len(){dst.truncate(n as usize);return String::from_utf8(dst).unwrap();}
        dst.resize(n as usize,0);
    }
}
'''+s[s.index('#[cfg(all(test, not(exact_baked_shaders)))]'):]
    path.write_text(s)
    path=src/'particles.rs'
    s=path.read_text()
    s=s[:s.index('        let mut source = self.other.patch_shader')] + """
        let source=self.other.patch_shader(wgsl,faults);
        let mut bytes=vec![0;source.len()+exact_game_fx::LOCAL_WGSL.len()+8192];
        loop {
            let n=crate::g2::g2_particle_shader(source.as_bytes(),exact_game_fx::LOCAL_WGSL.as_bytes(),
                exact_game_fx::REGION_VERTEX.as_bytes(),exact_game_fx::REGION_PICTURE.as_bytes(),REGIONS,&mut bytes).unwrap();
            assert_ne!(n,u32::MAX);
            if n as usize<=bytes.len(){bytes.truncate(n as usize);return String::from_utf8(bytes).unwrap();}
            bytes.resize(n as usize,0);
        }
    }
""" +s[s.index('    fn sync(&mut self, sprites:',s.index('        let mut source = self.other.patch_shader')):]
    s=s[:s.index('const PICTURE: &str')].rsplit('#[cfg(not(exact_baked_shaders))]',1)[0] + s[s.index('"#;',s.index('const SOURCE: &str'))+3:]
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
