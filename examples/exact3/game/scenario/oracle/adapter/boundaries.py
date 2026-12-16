from pathlib import Path
here=Path(__file__).parent

def boundaries(src,body):
    p=src/'drive.rs'
    code=p.read_text().replace('use crate::{Expect, Line,','use crate::{Line,')
    code=body(code,'pub fn encode(&self)',(here/'encode.rs').read_text())
    a=code.index("        let start = self")
    code=code[:a]+'''        let start=self.start.as_ref();
        let status=scenario_k::sc_start_drive(start.is_some(),matches!(start.map(|s|&s.origin),Some(Origin::New{..}))).unwrap();
        if status!=0 {return Err(sc_drive_message(status,0,"",""))}
        let start=start.unwrap();
        let Origin::New{arguments,seed,identity}=&start.origin else {unreachable!()};
'''+code[code.index('        let mut drive = Drive',a):]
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
    code=body(code,'pub fn new(id:', '        frozen_view(id,width,height,scale,&[],Vec::new())')
    code=code.replace('fn safe_area(mut self','fn safe_area(self')
    code=body(code,'pub fn safe_area(', '        frozen_view(self.id,self.size[0],self.size[1],self.scale,&[top,right,bottom,left].map(f32::to_bits),self.anchors)')
    code=body(code,'pub fn new<A: Data>', '        frozen(0,seed,identity,vec![],||data::encode(arguments),None)')
    code=body(code,'pub fn save(', '        frozen(1,0,Identity::default(),bytes,||unreachable!(),None)')
    code=body(code,'pub fn save_with(', '        frozen(3,0,Identity::default(),bytes,||unreachable!(),Some(source))')
    code=body(code,'pub fn capsule(', '        frozen(2,tick,identity,vec![],||capsule.encode(),None)')
    code+=(here/'freeze.rs').read_text()
    a=code.index('    pub(crate) fn make(')
    code=code[:a]+code[code.index('    pub(crate) fn pointer(',a):]
    code+="""
impl ViewStart {
    pub(crate) fn make_with(&self,anchors:&[scenario_k::ScAnchor],names:&[Vec<u8>])->View {
"""+(here/'view.rs').read_text()+'    }\n}\n'
    code=body(code,'fn from(value: PersonSettings)',"""
        let flags=scenario_k::sc_settings(value.reduced_motion,value.increased_contrast,value.dark).unwrap();
        Self{reduced_motion:flags&1!=0,increased_contrast:flags&2!=0,dark:flags&4!=0,
            #[cfg(debug_assertions)] prove_present:flags&8!=0,
            #[cfg(debug_assertions)] prove_scratch:flags&16!=0}""")
    code=body(code,'pub(crate) fn has(', """
        let mut data=Vec::new();
        for name in &self.actions {
            data.extend((u32::try_from(name.len()).expect("length exceeds field width")).to_le_bytes());
            data.extend(name.as_bytes());
        }
        scenario_k::sc_has_action(&data,action.as_bytes()).unwrap()""")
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
    code=code[:code.index('/// How a drive')]+code[code.index('/// Runs a drive'):]
    code=body(code,'pub fn drive_program<',"""
    let args=std::env::args_os().skip(1).collect::<Vec<_>>();
    let result=drive_command::<G>(&args,made);
    let code=scenario_k::sc_exit(result.is_ok()).unwrap();
    let text=result.unwrap_or_else(|s|s);
    if code==0 { print!("{text}"); } else { eprintln!("{text}"); }
    ExitCode::from(code as u8)""")
    p.write_text(body(code,'pub fn drive_command<',(here/'program.rs').read_text()))
    p=src/'wasm.rs'
    code=p.read_text()
    code=code[:code.index('    held: bool,')]+'''    st:[u32;5],
}
impl DriveBuffer {
'''+(here/'buffer.rs').read_text()+code[code.index('/// Exports a game'):]
    p.write_text(code.replace('            drop(b);','            let mut b=b; b.retire();\n            drop(b);'))
