from pathlib import Path

def report(code,body):
    code=body(code,'pub fn opened(name:', '        Self::init(name.into(),None)')
    code=body(code,'pub fn refused(name:', '        Self::init(name.into(),Some(why.into()))')
    code=body(code,'pub fn tick(&self)', """
        let (tag,m,c)=match self{Self::Message(m)=>(0,m.tick.0,0),Self::Cue{cue,..}=>(1,0,cue.key.tick.0)};
        Tick(scenario_k::sc_entry_tick(tag,m,c).unwrap())""")
    code+=Path(__file__).with_name('header.rs').read_text()
    code=body(code,'pub(crate) fn here()', """
        let mut bytes=[0;16];
        let n=scenario_k::sc_profile(cfg!(debug_assertions),&mut bytes).unwrap();
        Self::new(std::str::from_utf8(&bytes[..n as usize]).unwrap(),target_triple(),true)""")
    code=body(code,'fn target_triple()', """
    let flags=cfg!(target_vendor="apple") as u32+2*cfg!(target_abi="sim") as u32
        +4*cfg!(target_abi="macabi") as u32+8*cfg!(target_env="p1") as u32
        +16*cfg!(target_env="musl") as u32+32*cfg!(target_env="msvc") as u32;
    let mut bytes=[0;128];
    let n=scenario_k::sc_triple(std::env::consts::ARCH.as_bytes(),std::env::consts::OS.as_bytes(),flags,&mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()""")
    return body(code,'pub(crate) fn joined<', """
    let mut data=Vec::new();
    for value in values {
        let text=value.to_string();
        data.extend((u32::try_from(text.len()).expect("length exceeds field width")).to_le_bytes());
        data.extend(text.as_bytes());
    }
    let mut bytes=vec![0;data.len()+4];
    let n=scenario_k::sc_joined(&data,&mut bytes).unwrap();
    assert_ne!(n,u32::MAX);
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()""")
