"""Overlay the implementation in scratch. Never edit the reference or tests."""
from pathlib import Path

here=Path(__file__).resolve().parent

def install(d,work):
    src=d/'src'
    # Only the generated ABI module may use unsafe code.
    (d/'build.rs').write_text('''
fn main() {
    println!("cargo:rerun-if-env-changed=T262_BINDINGS");
    println!("cargo:rustc-link-search=native={}", std::env::var("T262_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=t262");
}
''')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text().replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+
                   '\n#[allow(unsafe_code)] mod generated { include!(env!("T262_BINDINGS")); }\nuse generated::ffi;\n')

    def replace(file, start, end, body):
        path=src/(file+'.rs')
        s=path.read_text()
        a=s.index(start)
        b=s.index(end,a+len(start)) if end else len(s)
        path.write_text(s[:a]+body+'\n'+s[b:])

    def adapter(name):
        return (here/(name+'.rs')).read_text()

    replace('suite','pub fn selected','pub fn sample',
            'pub fn selected(path:&str)->bool { crate::ffi::t262_selected(path.as_bytes()).unwrap() }\n')
    replace('meta','pub fn parse',None,adapter('meta'))
    replace('meta','self.flags.iter()', '\n    }',
            'self.flags.iter().any(|f| crate::ffi::t262_flag(f.as_bytes(),name.as_bytes()).unwrap())')
    replace('run','pub fn judge(',None,adapter('judge'))
    replace('run','pub fn verdict(', '/// Every run the suite',adapter('verdict'))
    replace('run','    let other = if profile.can_block', '    if let Some(name) = refused_call',adapter('plan'))
    replace('run','matches!(self, State::Passed | State::PassedStrict)','\n    }',
            'crate::ffi::t262_passed(self.index() as u32).unwrap()')
    replace('suite','use sha2::', 'use std::path','')
    replace('suite','hex(&Sha256::digest(&bytes))', '));','sha(&bytes)')
    replace('suite','fn hex(', 'pub fn fingerprint',adapter('digest'))
    replace('suite','const ENGINES:', 'pub struct Dir',adapter('suite'))
    replace('suite','list.len() != m.files', ' {\n        return Err(format!(',
            '!crate::ffi::t262_verify(found.as_bytes(),m.digest.as_bytes(),list.len() as u64,m.files as u64).unwrap()')
    replace('suite','let late = meta','        if owed > 0',
            'owed=crate::ffi::t262_sample_step(i as u32,owed,meta.negative.map_or(0,|n|n.phase as u32+1)).unwrap();')
    replace('suite','let ok = |t: &str|', '    let read =',
            'let ok=|t:&str| crate::ffi::t262_fits(t.as_bytes()).unwrap();')
    replace('totals','use sha2::','use std::collections','')
    replace('totals','pub fn directory',None,adapter('totals'))
    replace('cli','fn flat(', 'struct Worker',adapter('cli'))
    replace('cli','        let state = match w.lines.recv_timeout','        states.lock()',adapter('worker'))
    path=src/'cli.rs'
    s=path.read_text().replace('match args.first().map(String::as_str)', '''match crate::ffi::t262_command(
        args.first().map_or(&[],String::as_bytes),args.get(1).map_or(&[],String::as_bytes),args.len()>1).unwrap()''')
    for i,key in enumerate(['verify','run','worker'],1):
        s=s.replace(f'Some("{key}") =>', f'{i} =>')
    path.write_text(s)
    replace('cli','Some("sample") =>','        _ => Err(','''4=>sample(Path::new(&args[1])),
        5=>run_sample(engine,&args[1..]),''')
