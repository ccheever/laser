from pathlib import Path
here=Path(__file__).parent

def boundaries(src,body):
    p=src/'drive.rs'
    code=p.read_text()
    code=body(code,'pub fn encode(&self)',(here/'encode.rs').read_text())
    start=code.index('        let mut tick = Tick(0);')
    p.write_text(code[:start]+(here/'plan.rs').read_text()+code[code.index('        Ok(drive)',start):])
    p=src/'start.rs'
    code=p.read_text().replace('shared_sort_by, Data','Data')
    code=code.replace('let unit = |value| exact_game_core::math::round(value * 64.0) as i32;',
                      'let unit = |value:f32| scenario_k::sc_unit(value.to_bits()).unwrap();')
    code=code.replace('shared_sort_by(&mut actions, Ord::cmp);\n        actions.dedup();','normalize_names(&mut actions);')
    code=body(code,'pub fn from_bindings(', """
        let mut actions=Vec::new();
        bindings.each(|owner,name,_,config|{
            if scenario_k::sc_binding(player.0 as u32,owner.0 as u32,config.is_some()).unwrap(){actions.push(name.to_owned());}
        });
        normalize_names(&mut actions);
        Self{player,actions}""")
    code=body(code,'fn normalize(&mut self)', '        normalize_names(&mut self.actions);')
    code+="""
fn normalize_names(names:&mut Vec<String>){
    let mut data=Vec::new();
    for name in &*names {
        data.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        data.extend(name.as_bytes());
    }
    let mut offsets=vec![0;names.len()];
    let count=scenario_k::sc_actions(&data,&mut offsets).unwrap();
    *names=offsets[..count as usize].iter().map(|&at|{
        let i=at as usize;
        let size=u32::from_le_bytes(data[i..i+4].try_into().unwrap()) as usize;
        String::from_utf8(data[i+4..i+4+size].to_vec()).unwrap()
    }).collect();
}
"""
    p.write_text(code)
    p=src/'program.rs'
    code=p.read_text()
    start=code.index('    let [mode, file]')
    end=code.index('    let bytes =',start)
    code=code[:start]+'''    let mode=arguments.first().and_then(|x|x.to_str()).unwrap_or("");
    let command=scenario_k::sc_command(arguments.len().try_into().unwrap(),mode.as_bytes()).unwrap();
    if command==u32::MAX {return Err(USAGE.into())}
    let file=&arguments[1];
    if command==3 {
        let drive=made().drive()?;
        std::fs::write(file,drive.encode()).map_err(|error| format!("the drive was not written to {file:?}: {error}"))?;
        return Ok(String::new());
    }
    let history=History::ALL[command as usize];
'''+code[end:]
    start=code.index('        let (tick, world, emitted)')
    code=code[:start]+'''        let mut buf=[0;64];
        let n=scenario_k::sc_print_pin(&mut buf,hash.tick.0,hash.world,hash.emitted).unwrap();
        pins.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());
'''+code[code.index('    }\n    Ok(pins)',start):]
    p.write_text(code)
    p=src/'wasm.rs'
    code=p.read_text()
    code=code[:code.index('/// Why a run')]+code[code.index('impl DriveBuffer {'):]
    code=code.replace('false => UNALLOCATED.as_bytes().to_vec(),','false => sc_reason(false,0),')
    code=code.replace('self.refusal = UNNAMED.as_bytes().to_vec();','self.refusal = sc_reason(true,u32::MAX);')
    start=code.index('                let pin =')
    code=code[:start]+'''                let ticks=hashes.iter().map(|h|h.tick.0).collect::<Vec<_>>();
                let world=hashes.iter().map(|h|h.world).collect::<Vec<_>>();
                let emitted=hashes.iter().map(|h|h.emitted).collect::<Vec<_>>();
                let mut pins=vec![0;3*hashes.len()];
                let count=scenario_k::sc_pack(&ticks,&world,&emitted,&mut pins).unwrap();
                self.pins=pins;
                count
'''+code[code.index('            }\n            Err(refusal)',start):]
    code+="""
fn sc_reason(held:bool,tag:u32)->Vec<u8>{
    let mut buf=[0;128];
    let n=scenario_k::sc_buffer(held,tag,&mut buf).unwrap();
    buf[..n as usize].to_vec()
}
"""
    p.write_text(code)
