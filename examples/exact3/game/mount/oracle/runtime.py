"""Audit completed calls in the generated, disposable test bindings."""
from pathlib import Path
import json, os, re, subprocess as sp

def instrument(src):
    # No counters in production K. One file per completed binding per
    # test binary, written only after the native call returned success.
    path=src/'api.rs'
    def marker(match):
        name=match[1]
        return match[0]+'''
    static SEEN: std::sync::Once = std::sync::Once::new();
    SEEN.call_once(|| {
        if let Some(dir) = std::env::var_os("GM_CALLS") {
            std::fs::write(std::path::Path::new(&dir).join("'''+name+'''"), b"ok").unwrap();
        }
    });'''
    code=path.read_text()
    text=re.sub(r'pub fn (gm_\w+|gh_pixels)\([^\n]+\{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',marker,code)
    needed=set(re.findall(r'^pub fn (gm_\w+|gh_pixels)\(',code,re.M))
    assert needed and text.count('static SEEN:')==len(needed)
    path.write_text(text)
    return needed

def check(tmp,expected):
    observed={n.name for n in (tmp/'calls').iterdir() if n.read_bytes()==b'ok'}
    assert observed==expected,("missing completed calls",sorted(expected-observed))
    (tmp/'bindings.json').write_text(json.dumps(sorted(observed)))
    print(len(observed),"verified bindings",flush=True)

def limits(tmp,flags,name):
    binary=tmp/("limits-"+name)
    cmd=["rustc","--edition=2021","oracle/limits.rs","-o",binary,*flags]
    if name=="adapter": cmd.append("-lstatic=mount")
    sp.run(cmd,check=True)
    data=sp.check_output([binary])
    (tmp/(name+"-limits.txt")).write_bytes(data)
    assert data==Path('oracle/limits.txt').read_bytes(),data
