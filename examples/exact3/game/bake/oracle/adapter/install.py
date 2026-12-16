def patch(text,start,end,body):
    i=text.index(start)
    return text[:i]+body+text[text.index(end,i):]

s=lib.read_text()
s=patch(s,'        match name {','\n}\n','''        let mut why=vec![0;name.len()+96];
        let op=k::gb_parse(name.as_bytes(),&mut why).unwrap();
        if op>>32!=0{
            why.truncate(op as u32 as usize);
            return Err(String::from_utf8(why).unwrap())
        }
        Ok([Self::Vulkan,Self::MetalMacOs,Self::MetalIos,Self::MetalIosSimulator][op as usize])
    }
    pub fn name(self)->&'static str {
        static NAMES: [std::sync::OnceLock<String>;4]=[const{std::sync::OnceLock::new()};4];
        NAMES[self as usize].get_or_init(||{
            let mut s=vec![0;8];
            s.truncate(k::gb_name(self as u32,&mut s,0).unwrap() as usize);
            String::from_utf8(s).unwrap()
        })
    }
    pub fn capabilities(self)->Capabilities{Capabilities(k::gb_caps(self as u32).unwrap().into())}
    pub fn target_format(self)->Format{
        match k::gb_format(self as u32).unwrap(){0=>Format::Rgba8Unorm,2=>Format::Bgra8Unorm,_=>unreachable!()}
    }
    pub fn metal_target(self)->Option<MetalTarget>{
        [MetalTarget::MacOs,MetalTarget::Ios,MetalTarget::IosSimulator].get(k::gb_metal(self as u32).unwrap() as usize).copied()
    }'''.replace('s.truncate(k::gb_name(self as u32,&mut s,0).unwrap() as usize);','let n=k::gb_name(self as u32,&mut s,0).unwrap();s.truncate(n as usize);'))
s=patch(s,'        let mut out = String::new();','\n    }','''        let mut bytes=vec![0;self.world.len()+384];
        let n=k::gb_meta(self.world.as_bytes(),self.target as u32,&self.bundle_sha256,&self.manifest_sha256,self.key_rows.try_into().unwrap(),self.shader_count.try_into().unwrap(),self.layout_count.try_into().unwrap(),&mut bytes).unwrap();
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()''')
s=patch(s,'    let mut out = String::with_capacity(64);','\n}', '''    let mut bytes=vec![0;64];
    assert_eq!(k::gb_hex(digest,&mut bytes,0).unwrap(),64);
    String::from_utf8(bytes).unwrap()''')
s=s.replace('decode_vulkan_manifest, sha256,','decode_vulkan_manifest,')
s+='''
fn sha256(src:&[u8])->[u8;32]{
    let mut bytes=[0;32];
    assert_eq!(k::gm_sha256(src,&mut bytes).unwrap(),32);
    bytes
}
'''
s=s.replace('if decl.layouts.is_empty() {','if k::gb_declare(true,!decl.layouts.is_empty(),true,true,false).unwrap()==1 {')
s=patch(s,'        if !reflection\n','        {\n            return Err','''        if k::gb_declare(false,false,true,false,reflection.entries.iter().any(|e|e.stage==Stages::Compute)).unwrap()!=0
''')
s=s.replace('if !reflection.entries.iter().any(|e| e.stage == Stages::Vertex) {','if k::gb_declare(true,true,true,reflection.entries.iter().any(|e|e.stage==Stages::Vertex),false).unwrap()!=0 {')
s=s.replace('by_text: BTreeMap<String, usize>,','source:Vec<u8>,ends:Vec<u32>,').replace('handles: BTreeMap<u32, usize>,','handles:Vec<u32>,')
s=s.replace('impl CaptureAccumulator {','''impl CaptureAccumulator {
    fn find(&self,text:&str)->Option<usize>{
        let id=k::gb_module(text.as_bytes(),&self.source,&self.ends).unwrap() as usize;
        (id!=self.ends.len()).then_some(id)
    }
    fn append(&mut self,text:&str){
        self.source.extend_from_slice(text.as_bytes());
        self.ends.push(self.source.len().try_into().unwrap());
    }
    fn lookup(&self,handle:u32)->Option<usize>{
        let id=k::gb_lookup(&self.handles,handle).unwrap();
        (id!=u32::MAX).then_some(id as usize)
    }''')
for name in ['text','decl.wgsl']:
    s=s.replace('self.by_text.get(&'+name+').copied()','self.find(&'+name+')')
    s=s.replace('self.by_text.insert('+name+'.clone(), idx);','self.append(&'+name+');')
s=s.replace('self.handles.insert(handle.index, idx);','''if !k::gb_bind(&mut self.handles,handle.index,idx as u32).unwrap(){
                        self.handles.resize(self.handles.len()+3,0);
                        assert!(k::gb_bind(&mut self.handles,handle.index,idx as u32).unwrap());
                    }''').replace('let &idx = self.handles.get(&desc.shader.index)','let idx = self.lookup(desc.shader.index)')
s=s.replace('let slice = frame.bytes.get(start..end).ok_or_else(|| {','let slice = (k::gb_range(&frame.bytes,code.offset,code.length).unwrap()!=1).then(||&frame.bytes[start..end]).ok_or_else(|| {')
s=s.replace('    if spec.frames == 0 {','''    let probes:Vec<_>=spec.probes.iter().map(|p|p.frame).collect();
    let bad=k::gb_probe(spec.frames,&probes).unwrap();
    if bad==0 {''')
s=s.replace('for probe in spec.probes {\n        if probe.frame >= spec.frames {','if bad!=u32::MAX { let probe=&spec.probes[(bad-1) as usize]; {')
s=patch(s,'        let clock = FrameClock {','        for probe','''        let mut clock=[0;3];
        assert!(k::gb_clock(index,spec.period_ns,&mut clock).unwrap());
        let clock=FrameClock{began:HostTime(clock[0]),target:HostTime(clock[1]),period:clock[2]};
''')
s=s.replace('let mut bundle = captured.table.encode();\n    bundle.extend_from_slice(&manifest);','''let table=captured.table.encode();
    let mut bundle=vec![0;table.len()+manifest.len()];
    assert_eq!(k::gb_bundle(&table,&manifest,&mut bundle).unwrap() as usize,bundle.len());''')
s=s.replace('let mut actual_pairs = BTreeSet::new();','let mut actual_pairs = Vec::new();')
s=s.replace('let mut present_keys = BTreeSet::new();','let mut present_keys = Vec::new();')
s=s.replace('present_keys.insert(','present_keys.push(').replace('actual_pairs.insert(','actual_pairs.push(')
s=s.replace('            for (selection, row) in &keys.0 {\n                if !present_keys.contains(&row.key) {','''            let raw_keys:Vec<u8>=present_keys.iter().flat_map(|x|x.0).collect();
            let raw_pairs:Vec<u8>=actual_pairs.iter().flat_map(|(k,h)|k.0.into_iter().chain(*h)).collect();
            let required:Vec<u8>=keys.0.values().flat_map(|row|row.key.0).collect();
            if let Some((selection,row))=keys.0.iter().nth(k::gb_missing(&required,&raw_keys,32).unwrap() as usize) { {''')
s=s.replace('for pair in expected_pairs {\n                    if !actual_pairs.contains(pair) {','''let bytes:Vec<u8>=expected_pairs.iter().flat_map(|(k,h)|k.0.into_iter().chain(*h)).collect();
                if let Some(pair)=expected_pairs.iter().nth(k::gb_missing(&bytes,&raw_pairs,64).unwrap() as usize) { {''')
for expr in ['shaders.len(), actual_pairs.len()','present_keys.len(), variants.len()']:
    s=s.replace('Ok(('+expr+'))','Ok((k::gb_count(target as u32,&raw_keys,&raw_pairs,false).unwrap() as usize,k::gb_count(target as u32,&raw_keys,&raw_pairs,true).unwrap() as usize))')
lib.write_text(s)
s=lib.read_text()
s=patch(s,"    let table = expected_table_inner(\n        spec.name,","\n}\n\n/// Bake a complete",(oracle/'adapter/capture.rs').read_text())
s=patch(s,"        if self.modules.is_empty()", "        Ok(CapturedShaders { table, modules })",'''        let keys:Vec<u8>=table.0.values().flat_map(|row|row.key.0).collect();
        let actual:Vec<_>=self.modules.iter().flat_map(|m|m.key.0).collect();
        let layouts:Vec<_>=self.modules.iter().map(|m|m.layouts.len().try_into().unwrap()).collect();
        let mut keep=vec![0;layouts.len()];
        let result=k::gb_finalize(&keys,&actual,&layouts,&mut keep).unwrap();
        let i=result as u32 as usize;
        match result>>32 {
            0=>{}
            1=>return Err(format!("{world}: world emitted zero shader modules during bake capture")),
            2=>return Err(format!("{world}: captured pipeline for shader key {} absent from expected selection table",hex_encode(&self.modules[i].key.0))),
            3=>{
                let (selection,row)=table.0.iter().nth(i).unwrap();
                return Err(format!("{world}: expected selection `{}` {:?} (key {}) captured no pipeline during bake",selection.name,selection.words,hex_encode(&row.key.0)));
            }
            _=>unreachable!()
        }
        let mut values:Vec<_>=self.modules.into_iter().map(Some).collect();
        let modules=keep[..i].iter().map(|id|values[*id as usize].take().unwrap()).collect();
''')
s=patch(s,"    for module in &captured.modules {","    if requests.is_empty()",'''    let mut cursor=[0;3];
    let counts:Vec<u32>=captured.modules.iter().map(|m|m.layouts.len().try_into().unwrap()).collect();
    let mut source_sha256=[0;32];
    while k::gb_bake(&mut cursor,&counts).unwrap()==1 {
        let module=&captured.modules[cursor[0] as usize];
        if cursor[2]==0{source_sha256=sha256(module.wgsl.as_bytes());}
        requests.push(ShaderRequest{source_sha256,wgsl:&module.wgsl,vertices:&module.layouts[cursor[2] as usize]});
    }
''')
lib.write_text(s)
s=patch(s,'    let text = format!("renderer=none','/// Verify a baked bundle',(oracle/'adapter/storage.rs').read_text())
s=patch(s,'    let game_target = match target {','    bake_captured(spec.name,', '''    let game_target=match target.metal_target(){
        None=>GameTarget::Vulkan(open_pinned_spirv_validator()?),
        Some(metal)=>GameTarget::Metal(metal,MetalMathMode::DefaultFast)
    };
''')
s=patch(s,'    let game_target = match target {','    bake_captured(spec.name,', '''    let game_target=match target.metal_target(){
        None=>GameTarget::Vulkan(open_pinned_spirv_validator()?),
        Some(metal)=>GameTarget::Metal(metal,MetalMathMode::DefaultFast)
    };
''')
lib.write_text(s)
s=s.replace('let table=captured.table.encode();','let table=encode_table(&captured.table);')
s=s.replace('ShaderKeys::decode(bundle)','decode_table(bundle)')
s=s.replace('Row::new(key, &decl.wgsl)','Row{key,text:k::rc_text_digest(decl.wgsl.as_bytes()).unwrap()}')
lib.write_text(s+'\n'+(oracle/'adapter/table.rs').read_text())
