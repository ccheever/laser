"""Generate typed answer-only doubles for the test bindings. No native struct padding."""
import re

def double(name,code):
    head=code.splitlines()[0]
    scalar=re.search(r'Result<(\w+),',head)[1]
    save=[]
    load=[]
    def value(field,kind):
        if kind=='bool':
            save.append(f'data.push({field}.into());')
            load.append(f'{field}=take::<1>(&mut file)[0]!=0;')
        else:
            save.append(f'data.extend_from_slice(&{field}.to_le_bytes());')
            load.append(f'{field}={kind}::from_le_bytes(take(&mut file));')
    if scalar=='WebProgress':
        for key in ('status','attempted','published','remaining','detail'):
            value('out_ret.'+key,'u32')
    else: value('out_ret',scalar)
    for field,kind in re.findall(r'(\w+): &mut (\[\w+\]|\w+)',head):
        if kind=='WebRequest':
            for key in ('serial','epoch','operation','handle','payload','capacity'):
                value(field+'.'+key,'u64' if key in ('serial','epoch') else 'u32')
        elif kind=='[u8]':
            save.append(f'data.extend_from_slice({field});')
            load.append(f'file.read_exact({field}).unwrap();')
        else:
            assert kind=='[u32]'
            save.append(f'for v in {field}.iter() {{data.extend_from_slice(&v.to_le_bytes());}}')
            load.append(f'for v in {field}.iter_mut() {{*v=u32::from_le_bytes(take(&mut file));}}')
    before='''
    if let Some(mut file)=super::test_answers::stream("NAME",true) {
        use std::io::Read;
        fn take<const N:usize>(f:&mut std::fs::File)->[u8;N] {
            let mut bytes=[0;N]; f.read_exact(&mut bytes).unwrap(); bytes
        }
        LOAD
        crate::observed("answer/NAME");
        return Ok(out_ret)
    }
    '''.replace('NAME',name).replace('LOAD','\n        '.join(load))
    after='''
    if let Some(mut file)=super::test_answers::stream("NAME",false) {
        use std::io::Write;
        let mut data:Vec<u8>=Vec::new();
        SAVE
        file.write_all(&data).unwrap();
    }
    '''.replace('NAME',name).replace('SAVE','\n        '.join(save))
    assert 'let st = unsafe' in code and 'Ok(out_ret)' in code
    return code.replace('Ok(out_ret)',after+'Ok(out_ret)').replace('let st = unsafe',before+'let st = unsafe')

HELPER='''
mod test_answers {
    use std::{fs::File,sync::{Mutex,MutexGuard,OnceLock}};
    // A process runs either a normal suite or a control for exactly one entry.
    pub fn stream(name:&str,replay:bool)->Option<MutexGuard<'static,File>> {
        static STATE:OnceLock<Option<(String,bool,Mutex<File>)>>=OnceLock::new();
        let (entry,mode,file)=STATE.get_or_init(|| {
            let entry=std::env::var("MODULES_ANSWER").ok()?;
            let replay=std::env::var_os("MODULES_REPLAY").is_some();
            let path=std::env::var_os("MODULES_BYTES").unwrap();
            let file=if replay {File::open(path)} else {File::create(path)}.unwrap();
            Some((entry,replay,Mutex::new(file)))
        }).as_ref()?;
        if name==entry && replay==*mode {Some(file.lock().unwrap())} else {None}
    }
}
'''
