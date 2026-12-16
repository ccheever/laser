"""Fault only the generated binding in the scratch oracle, before or after K."""
from pathlib import Path
import re

PROBES = ['web_census_'+key for key in ('issue','change','apply','unmapped','active_message','hatch_message','compiler','account_location')]


def install(work):
    source=(work/'webcensus.rs').read_text()
    for i,name in enumerate(PROBES,1):
        pattern=r'(pub fn '+name+r'\([^\n]+\{\n)(.*?LaserError::from_status\(st\)\?;\n)'
        m=re.search(pattern,source,re.S)
        assert m,name
        body=(m[1]+f'    let fault=super::FAULT.load(std::sync::atomic::Ordering::Relaxed);\n'
              +f'    if fault=={3*i+1} {{ return Ok(Default::default()); }}\n'
              +m[2]+f'    if fault=={3*i+2} {{ return Ok(Default::default()); }}\n')
        source=source[:m.start()]+body+source[m.end():]
    import json
    source+='\nstatic FAULT: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);\n'
    source+=f'pub const PROBES:[&str;{len(PROBES)}]={json.dumps(PROBES)};\n'
    source+='''pub fn fault(name:&str,mode:usize) {
        let i=PROBES.iter().position(|&n|n==name).unwrap()+1;
        FAULT.store(if mode==0 {0} else {3*i+mode},std::sync::atomic::Ordering::Relaxed);
    }
'''
    dest=work/'oracle_bindings.rs'
    dest.write_text(source)
    return dest
