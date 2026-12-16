from pathlib import Path
import json

def collect(tool,copy,run,record):
    root=tool/'src/build'
    def read(name):
        return (root/(name+'.rs')).read_text()
    def item(src,label):
        start=src.index(label)
        return src[start:src.index('\n}',start)+2]
    def header(s,k):
        a=s.index('const '+k+':')
        return 'pub '+s[a:s.index('";',a)+2]
    out=tool/'examples'
    out.mkdir(exist_ok=True)
    (out/'at_edges.rs').write_bytes(Path('oracle/edges.rs').read_bytes())
    (out/'headers.in').write_text(header(read('swift_hooks'),'IBEX_CARRIER_C_HEADER')+'\n'+header(read('gesture_hooks'),'GESTURE_BRIDGE_C_HEADER'))
    (out/'sdui.in').write_text(read('sdui').split('#[cfg(test)]')[0])
    (out/'core.in').write_text('use std::path::{Path,PathBuf};\n'+item(read('core_product'),'pub(super) fn artifact_archive'))
    (out/'raster.in').write_text(read('row_raster').split('/// Emit `Links.swift`')[0])
    data=run('cargo','run','--locked','--offline','--quiet','-p','exact-apple-tool','--example','at_edges',cwd=copy)
    rows=sorted(set(data.splitlines()))
    for l in rows: json.loads(l)
    text='\n'.join(rows)+'\n'
    ref=Path('oracle/edges.jsonl')
    if record:ref.write_text(text)
    assert ref.read_text()==text
    return len(rows)
