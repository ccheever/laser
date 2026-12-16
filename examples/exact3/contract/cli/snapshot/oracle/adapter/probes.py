"""Generate one early return and one result substitution per ABI entry."""
from pathlib import Path
import re, subprocess

def probes(work, modules, args, bindings):
    names=[]
    def altered(m):
        name,ty=m.group(2),m.group(3)
        if name not in exported: return m.group(0)
        names.append(name)
        fake='false' if ty=='bool' else '0'
        before=f'    if std::env::var("SNAPSHOT_FAULT").as_deref()==Ok("skip/{name}") {{ return Ok({fake}); }}\n'
        after=f'''
    if std::env::var("SNAPSHOT_FAULT").as_deref()==Ok("replace/{name}") {{ return Ok({fake}); }}
    if std::env::var_os("SNAPSHOT_VISITS").is_some() {{
        eprintln!("SNAPSHOT_VISIT {{}} {name}",std::thread::current().name().unwrap_or("anonymous"));
    }}
'''
        return m.group(1)+before+m.group(4)+after+'    Ok(out_ret)'
    for module in modules:
        exported=re.findall(r'@export_abi\npub fn (cli_\w+)\(', (work/(module+'.lsrk')).read_text())
        source=(work/f'abi/{module}.rs').read_text()
        text=re.sub(r'^(pub fn (cli_\w+)\([^\n]*\) -> Result<(\w+), LaserError> \{\n)(.*?)    Ok\(out_ret\)',
                    altered,source,flags=re.M|re.S)
        (work/f'probe_{module}.rs').write_text(text)
    assert names and len(names)==len(set(names))
    (work/'probe_names').write_text('\n'.join(names)+'\n')
    helper="""
pub fn rust_answer(name:&str)->bool {
    if std::env::var("SNAPSHOT_RUST").as_deref()!=Ok(name){return false;}
    eprintln!("SNAPSHOT_RUST {name}");
    true
}
"""
    (work/'probe.rs').write_text(bindings.replace('abi/','probe_')+helper)
    subprocess.run([{'link.rs':'probe.rs','libcli_k.rlib':'libprobe_k.rlib'}.get(a,a) for a in args],check=True)
