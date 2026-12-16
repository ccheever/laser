"""Replacement sites specific to the combined K graph."""
from pathlib import Path
import shutil
from .install import here,install,replace

def between(text,a,b,body):
    assert text.count(a)==1 and text.count(b)==1,(a,b)
    return text[:text.index(a)]+body+text[text.index(b):]

def full(dest,work):
    graph=work/'records'
    shutil.copy(work/'libdigest.a',graph)
    install(dest,graph)
    folder=dest/'loop/src/hourly'
    path=folder.with_suffix('.rs')
    s=replace(path.read_text(),'hourly_on',(here/'hourly.rs').read_text())
    s=between(s,'    live.sort_unstable();','\n}\n\nfn worker_settings','    lo_port::targets(live)')
    s=between(s,'    let mut bytes = diff.into_bytes();','\n}\n\n#[cfg(test)]\n#[path = "tests/artifacts.rs"]',(here/'source.rs').read_text())
    from .record import apply
    path.write_text(apply(s,between))
    path=folder/'deadlines.rs'
    s=between(path.read_text(),'        let mut phases =','        let bound =',(here/'bound.rs').read_text())
    path.write_text(s)
    path=folder/'lo_port.rs'
    path.write_text(path.read_text()+'\n'.join((here/f).read_text() for f in ['placements.rs','record.rs']))
