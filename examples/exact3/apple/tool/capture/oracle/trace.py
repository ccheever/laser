from workspace import original,work
from pathlib import Path
import subprocess
def trace():
    rust=(original/'apple/tool/src/build/clipboard.rs').read_text()
    (work/'attach.rs').write_text(Path('oracle/attach.rs').read_text()+rust[rust.index('pub fn attach('):])
    subprocess.run(['rustc','--edition=2021','attach.rs','-o','attach'],cwd=work,check=True)
    return subprocess.check_output([work/'attach'],text=True)
if __name__=='__main__':Path('oracle/attach.tsv').write_text(trace())

def linked():
    """Compare raw provider arguments, partial publication and error values."""
    harness=Path('oracle/attach.rs').read_text()
    harness=harness[:harness.index('    // The template')]+harness[harness.index('    push(step, lines.join'):]
    harness=harness.replace('s: String) -> Result<()> {\n        assert_eq!(s, "swift");',
                            's: impl AsRef<str>) -> Result<()> {\n        assert_eq!(s.as_ref(), "swift");')
    assert 's.as_ref()' in harness
    harness=harness.replace('            let mut calls =', '            println!("case {reuse} {fail} {r:?} {a:?} {b:?}");\n            let mut calls =')
    # The final arguments are opaque. No path splitting, directive expansion
    # or line splitting is allowed after a value has been supplied.
    harness=harness.replace('"$sdk"', '"sdk with spaces\\n$link"').replace('"$triple"', '"$flags"')
    harness=harness.replace('"$build"', '"build dir"').replace('"$root"', '"root dir"')
    bridge=Path('oracle/adapter/bridge.rs').read_text()
    bindings='mod k {\n'+bridge[:bridge.index('pub(crate) mod ')]
    bindings+=bridge[bridge.index('pub(crate) fn render('):bridge.index('pub(crate) fn pair(')]+'}\n'
    bindings=bindings[:-2]+'''
    pub mod swift {
        pub fn content(slice:&str,alias:&str)->Result<String,String>{
            Ok(crate::exact_module_schema::codegen::generate_swift6(&(),slice,alias)?.content)
        }
    }
}
'''
    outputs=[]
    for name,path in [('stock',original/'apple/tool/src/build/clipboard.rs'),
                      ('linked',Path('oracle/adapter/clipboard.rs'))]:
        text=path.read_text()
        source=harness+(bindings if name=='linked' else '')+text[text.index('pub fn attach('):]
        file='argv-'+name
        (work/(file+'.rs')).write_text(source)
        cmd=['rustc','--edition=2021','-Aunused','-O',file+'.rs','-L','.','-lstatic=capture','-o',file]
        subprocess.run(cmd,cwd=work,check=True)
        outputs.append(subprocess.check_output([work/file],text=True))
        (work/(file+'.txt')).write_text(outputs[-1])
    assert outputs[0]==outputs[1]
    traces=sum(line.startswith('case ') for line in outputs[0].splitlines())
    assert traces==14
    return dict(command='oracle/trace.py linked()',traces=traces)

def matrix(count=1_000_000):
    # Both call the same deterministic providers, one call at a time.
    src=Path('oracle/matrix.rs').read_text()
    src+='''
mod k {
    include!(concat!(env!("CAP"), "/abi/capture.rs"));
    pub mod swift {
        pub fn content(slice:&str,alias:&str)->Result<String,String>{
            Ok(crate::exact_module_schema::codegen::generate_swift6(&(),slice,alias)?.content)
        }
    }
}
'''
    bridge=Path('oracle/adapter/bridge.rs').read_text()
    src=src.replace('mod k {','mod k {\n'+bridge[bridge.index('pub(crate) fn window('):bridge.index('pub(crate) fn pair(')])
    for name,path in [('stock',original/'apple/tool/src/build/clipboard.rs'),
                      ('port',Path('oracle/adapter/clipboard.rs'))]:
        text=path.read_text()
        src+='mod '+name+' { use super::*;\n'+text[text.index('pub fn attach('):]+'\n}\n'
    (work/'matrix.rs').write_text(src)
    cmd=['rustc','--edition=2021','-Aunused','-O','matrix.rs','-L','.','-lstatic=capture','-o','matrix']
    subprocess.run(cmd,cwd=work,check=True)
    calls=int(subprocess.check_output([work/'matrix',str(count)],text=True))
    assert calls==count
    return dict(command=' '.join(cmd),requests=calls)
