"""Run the original format expressions with deterministic path substitutions."""
from pathlib import Path
import subprocess

def harvest(tree,work):
    source=(tree/'loop/src/hourly/artifacts.rs').read_text()
    def extract(a,b,offset=0):
        i=source.index(a,offset)
        return source[i:source.index(b,i)]
    body=extract('const PRIVATE_CARGO:', '/// A row cannot silently')
    body+="""
    struct Dir;
    impl Dir {fn path(&self)->&std::path::Path {std::path::Path::new("/cache/child's guard")}}
    fn main() {
        let directory=Dir;
        let physical=std::path::Path::new("/root's checkout");
        let real="/actual/cargo";
        let declared=std::env::args().nth(1).unwrap()=="1";
        let inherited_path=std::ffi::OsString::from("/a path:/other's bin");
    """
    body+=extract('let script = format!(', 'command\n',source.index('fn cargo('))
    body+='std::fs::write("private.txt",script).unwrap();\n'
    body+=extract('let quote = |s:', 'let cargo = directory')
    body+='std::fs::write("wrapper.txt",script).unwrap();\n'
    sim=extract('let path = quote(', 'std::fs::write(&xcrun')
    body+=sim.replace('.ok_or("PATH is not UTF-8")?', '.unwrap()')
    body+='std::fs::write("simulator.txt",script).unwrap();\n}'
    (work/'guard.rs').write_text(body)
    for debug in [False,True]:
        subprocess.run(['rustc','--edition=2021','-Cdebug-assertions='+('yes' if debug else 'no'),'guard.rs'],cwd=work,check=True)
        subprocess.run(['./guard',str(int(debug))],cwd=work,check=True)
        yield ('wrapper-debug' if debug else 'wrapper'),(work/'wrapper.txt').read_bytes()
    for kind in ['simulator','private']:
        yield kind,(work/(kind+'.txt')).read_bytes()
