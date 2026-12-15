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
