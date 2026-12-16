"""Compile per-entry after-call substitutions against the original Rust decisions."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import observe

def check(work,flags,game,run):
    assets=Path(__file__).resolve().parents[1]
    sys.path.insert(0,str(assets.parent/'oracle/adapter'))
    import bypass
    names=observe.install(assets.parent)
    binding=bypass.instrument(work,work/'abi/unit.rs')
    program=(assets/'oracle/returns.rs').read_text()
    tests=re.findall(r'compare!\((rc_\w+),',program)
    assert set(tests)==names and len(tests)==len(names)
    queue=(work/'traces.rs').read_text().split('mod queue {',1)[1].rstrip()[:-1]
    queue+='''pub fn sample()->(u32,u32,u64,u32) {
        let a=Array{name:"pool",binding:0,size:[2,1],layers:1,levels:1,format:Format::Rgba8Unorm};
        let mut r=Renderer{epoch:0,slots:vec![Slot{registered:Registered{arrays:vec![a]},producer:Source(vec![0;8])}],
            gpu:Gpu{bound:8,writes:vec![],layer_bytes:0,still:false}};
        rewrite_layers::<false>(&mut r.gpu,&r.slots);
        let queued=r.gpu.writes.len() as u32;
        let mut w=Writer::default();
        write_layers::<false>(&mut r,&mut w);
        (queued,w.commands.len() as u32,r.epoch,r.gpu.writes.len() as u32)
    }'''
    program+='\nfn row(_: &str,_:Vec<u32>) {}\nmod original_queue {'+queue+'}\n'
    (work/'returns.rs').write_text(program)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,work/'returns.rs',
        '-Lnative='+str(work),'-lstatic=unit','-o',work/'returns',cwd=game)
    valid=run('./returns').splitlines()
    assert valid==tests
    rejected=[]
    for entry in tests:
        env=dict(os.environ,RC_CHECK_CALL='replace_'+entry)
        for arm in ['challenge','stock']:
            p=subprocess.run([work/'returns',entry,arm],cwd=work,text=True,
                             env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            assert 'REPLACED '+entry in p.stdout,p.stdout[-700:]
            if arm=='challenge':
                assert p.returncode==0,p.stdout[-700:]
            else:
                assert p.returncode and 'masked K result '+entry in p.stdout,p.stdout[-700:]
                rejected.append(entry)
    assert set(rejected)==names
    print('Return substitutions refused',len(rejected),flush=True)
    return dict(entries=valid,refused=rejected,command='RC_CHECK_CALL=replace_$entry ./returns $entry {challenge,stock}',
                probe_sha256=hashlib.sha256(program.encode()+binding.read_bytes()).hexdigest())
