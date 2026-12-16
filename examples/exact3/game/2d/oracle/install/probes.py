import re

def append(work,crate):
    def add(name,s):
        with (work/'src'/(name+'.rs')).open('a') as f:
            f.write('\n'+s+'\n')
    n=re.search(r'Text::new\(&"x".repeat\((\d+)\)',(crate/'tests/text.rs').read_text())[1]
    add('text','''
pub(super) fn inline_cases(){
    for text in ["","aλ🚀","\\n",&"x".repeat(128),&"x".repeat('''+n+''')]{
        let mut bytes=text.as_bytes().to_vec();
        let result=std::panic::catch_unwind(||Text::new(text,1.,[255;4]));
        let mut w=vec![bytes.len() as u32,if result.is_err(){280}else{0}];
        if let Ok(t)=result{bytes.extend(t.bytes);}
        bytes.extend([0;3]);
        w.extend(bytes.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())));
        crate::row("inline",&w);
    }
}''')
    src=(crate/'src/layers.rs').read_text()
    sample=re.search(r'let plain = (".*?");',src)[1]
    add('layers','''
pub(super) fn predicate_cases(){
    let plain='''+sample+''';
    for input in [plain,"", &format!("{plain}\\nfn particle_vertex() {{}}"), &format!("{plain}{plain}"), "fn particle_vertex"]{
        for hook in [false,true]{
            let got=layer_kinds(input.to_string(),if hook{Some(particle_layer_kinds)}else{None});
            let mut w=vec![hook as u32,input.len() as u32,got.len() as u32];
            let mut data=input.as_bytes().to_vec();
            data.extend(got.into_bytes());
            data.extend([0;3]);
            w.extend(data.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())));
            crate::row("predicate",&w);
        }
    }
}''')
    src=(crate/'src/particles.rs').read_text()
    i=src.index('if !REGIONS && matches!')
    body=src[i:src.index('        let files = REGIONS',i)].rstrip()[:-1]
    body=body.replace('!REGIONS','!regions').replace('row.name','"test"').replace('self.atlas.grid','[0x12345678u32,0x89abcdef]')
    body=body.replace('matches!(row.definition, Definition::Framed(..))','kind==2').replace('match row.definition','match kind').replace('Definition::Particle(e) | Definition::Framed(e, _)','0 | 2').replace('if e.world','if world').replace('Definition::Trail(_)','_')
    add('particles','''
pub(super) fn install_cases(){
    for kind in 0..3{
        for regions in [false,true]{
            for world in [false,true]{
                let initial:[u8;192]=std::array::from_fn(|i|i as u8);
                let got=std::panic::catch_unwind(||{
                    let mut bytes=initial;
                    let mut payloads:Vec<[u8;48]>=Vec::new();
'''+body+'''
                    payloads
                });
                let (code,answer)=match got{
                    Ok(v)=>(0,v.as_flattened().to_vec()),
                    Err(e)=>{
                        let msg=e.downcast_ref::<String>().unwrap();
                        (if msg.contains("content.regions"){1}else if msg.contains("space"){2}else{panic!()},initial.to_vec())
                    }
                };
                let mut w=vec![kind,regions as u32,world as u32,code];
                w.extend(answer.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())));
                crate::row("install",&w);
            }
        }
    }
}''')

    body=(crate/'src/particles.rs').read_text()
    patch=body[body.index('        source.push_str(exact_game_fx::LOCAL_WGSL)'):body.index('    fn sync(&mut self, sprites:')]
    add('particles', """
fn original_patch<const REGIONS:bool>(mut source:String)->String {
""" + patch + """
pub(super) fn particle_shaders(){
    use exact_game_fx::{LOCAL_WGSL,REGION_VERTEX,REGION_PICTURE};
    let mut tested=0;
    for base in ["","if particle.frame!=0xffffffffu{if in.meta_word==0u","if in.meta_word==0u; if in.meta_word==0u"] {
        for regions in [false,true] {
            let expected=if regions{original_patch::<true>(base.into())}else{original_patch::<false>(base.into())};
            let mut bytes=vec![0;expected.len()];
            let emit=|dst:&mut [u8]| k::g2_particle_shader(base.as_bytes(),LOCAL_WGSL.as_bytes(),REGION_VERTEX.as_bytes(),REGION_PICTURE.as_bytes(),regions,dst).unwrap() as usize;
            assert_eq!(emit(&mut []),expected.len());
            assert_eq!(emit(&mut bytes),expected.len());
            assert_eq!(bytes,expected.as_bytes());
            tested+=1;
            if base.is_empty(){
                let h=bytes.iter().fold(0u64,|h,&b|(h^b as u64).wrapping_mul(0x100000001b3));
                let mut words=vec![regions as u32,bytes.len() as u32,h as u32,(h>>32) as u32];
                let mut input=Vec::new();
                for part in [LOCAL_WGSL,REGION_VERTEX,REGION_PICTURE] {
                    words.push(part.len() as u32);
                    input.extend_from_slice(part.as_bytes());
                }
                input.extend([0;3]);
                words.extend(input.chunks_exact(4).map(|v|u32::from_le_bytes(v.try_into().unwrap())));
                crate::row("fxshader",&words);
            }
        }
    }
    std::fs::write("particle-count",tested.to_string()).unwrap();
}
""")

    cache=(crate/'src/sync.rs').read_text().split('use super::*;',1)[1].split('#[derive(Clone, Copy)]',1)[0]
    # Replace only the private key type. A u32 rank stands in for its Ord relation.
    cache=cache.replace('PayloadId','u32').replace('id.index()', 'id')
    add('sync',"""
mod ranked {
    use super::PAYLOAD;
""" + cache + """
    pub(super) fn cases(){
        let mut cache=GlyphCache::default();
        let mut trace=vec![];
        for (id,byte) in [(8,2),(3,5),(5,6),(3,8),(8,0),(1,1),(3,0),(5,0),(1,0)] {
            let pos=cache.slots.binary_search_by_key(&id,|s|s.0);
            let action=match (byte==0,pos.is_ok(),cache.slots.len()){
                (false,false,_)=>4,(false,true,_)=>5,(true,true,1)=>7,(true,true,_)=>6,_=>unreachable!()
            };
            let index=pos.unwrap_or_else(|i|i);
            if byte==0{cache.remove(id);}else{cache.insert(id,std::array::from_fn(|j|byte+j as u8),false);}
            let h=cache.slots.iter().flat_map(|s|s.1).fold(0u64,|h,b|(h^b as u64).wrapping_mul(0x100000001b3));
            trace.extend([action,index as u32,byte.into(),cache.slots.len() as u32,h as u32,(h>>32) as u32]);
        }
        crate::row("cacheedit",&trace);
    }
}
pub(super) fn cache_cases(){ranked::cases();}
""")
    page=(crate/'examples/picture_wait_wasm.rs').read_text()
    writer=page[page.index('    let bytes = record::write_picture'):page.index('    let shelf = Shelf::default()')]
    add('pictures', """
pub(super) fn page_assets(){
    use exact_game_asset::{catalogue,record,Cells,Entry,Kind,Place,Sampling,START};
    use exact_game_core::data;
""" + writer + """
    let book=catalogue::write(2,[1,0],&[entry],&[]);
    let mut words=vec![digest as u32,(digest>>32) as u32];
    assert_eq!((bytes.len(),book.len()),(40,92));
    words.extend(bytes.chunks_exact(4).chain(book.chunks_exact(4)).map(|c|u32::from_le_bytes(c.try_into().unwrap())));
    crate::row("pageassets",&words);
}
""")
