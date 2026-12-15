"""Compile the pinned functions verbatim alongside the adapter under test."""
import os
import re
from pathlib import Path
import subprocess as sp

src = Path(os.environ.get('RUST_TREE','.'))/'semantics/difftest/src'

def shrink(build, rounds):
    exposed = '''
pub fn ranges(events:&[Event])->Vec<std::ops::Range<usize>> {groups(events)}
pub fn normalized(p:&Plan,c:&mut Case)->(Vec<String>,Vec<usize>) {normalize(p,c)}
'''
    for name,file in [('original',src/'shrink.rs'),('adapted',Path('oracle/adapter.rs'))]:
        body=file.read_text().split('#[cfg(test)]\nmod tests {')[0]
        if name=='adapted':
            bypass = {'groups':'vec![]','run':'Err("skipped".into())',
                      'runner':'Shrunk{case:case.clone(),observation:vec![],kept:vec![],candidates:0}',
                      'divergence':'Ok((case.clone(),0))','normalize':'(vec![],vec![])'}
            for i,(entry,early) in enumerate(bypass.items()):
                branch=' if crate::SKIP.get()==Some(&'+str(i)+') { return '+early+'; }'
                body,n=re.subn(r'\bfn '+entry+r'\b[^{]*\{',lambda m:m.group()+branch,body)
                assert n==1
        (build/f'{name}.rs').write_text(body+exposed)
    (build/'main.rs').write_text(Path('oracle/shrink.rs').read_text()+'''
mod original;
mod adapted;
#[allow(unused_imports)] mod bindings {include!("abi/shrink.rs");}
use bindings::ffi as dt_ffi;
''')
    sp.run(['rustc','--edition=2021','-O','--cfg','test','-Adead_code',build/'main.rs',
            '-L',build,'-l','static=shrink','-o',build/'shrink'],check=True)
    result = sp.run([build/'shrink',str(rounds)],check=True,stdout=sp.PIPE,stderr=sp.PIPE)
    for i,entry in enumerate(bypass):
        fault=sp.run([build/'shrink','15',str(i)],capture_output=True)
        assert fault.returncode and b'panicked' in fault.stderr, entry
    return result.stdout,dict(jobs=rounds,attempts=int(result.stderr.split()[4]),bypasses=list(bypass))
