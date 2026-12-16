"""Replacement sites specific to the combined K graph."""
from pathlib import Path
import shutil
from .install import here,install,replace

def between(text,a,b,body):
    assert text.count(a)==1 and text.count(b)==1,(a,b)
    return text[:text.index(a)]+body+text[text.index(b):]

def full(dest,work):
    graph=work/'full'
    shutil.copy(work/'libdigest.a',graph)
    install(dest,graph)
    folder=dest/'loop/src/hourly'
    path=folder.with_suffix('.rs')
    s=replace(path.read_text(),'hourly_on',(here/'hourly.rs').read_text())
    s=between(s,'    live.sort_unstable();','\n}\n\nfn worker_settings','    lo_port::targets(live)')
    s=between(s,'    let mut bytes = diff.into_bytes();','\n}\n\n#[cfg(test)]\n#[path = "tests/artifacts.rs"]',(here/'source.rs').read_text())
    path.write_text(s)
    path=folder/'deadlines.rs'
    s=between(path.read_text(),'        let mut phases =','        let bound =',(here/'bound.rs').read_text())
    path.write_text(s)
    path=folder/'subset.rs'
    s=between(path.read_text(),'        let rows:BTreeMap','        let keep=closure',
              '        let after=super::lo_port::dependencies(units,&self.commands);\n')
    path.write_text(s)
    shutil.copy(graph/'abi/schedule.rs',folder/'lo_schedule.rs')
    path=folder/'lo_port.rs'
    s=between(path.read_text(),'    let pos:Vec','    let shell:Vec','    let pos=positions(&w,commands,&mut text);\n')
    s=s.replace('assert!(dst.len()<=(u32::MAX/2) as usize);\n        dst.resize(2*dst.len(),0);',
                'assert!(dst.len()<u32::MAX as usize);\n        dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);')
    path.write_text(s+'\nmod admission { include!("lo_schedule.rs"); }\n'+(here/'placements.rs').read_text())
