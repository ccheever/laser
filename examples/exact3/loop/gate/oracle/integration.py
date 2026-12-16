"""Stage adapter bodies with one independently bypassable seam per ABI call."""
from pathlib import Path
import collections
import os
import re
import subprocess

from adapter import install
import originals


def prepare(c):
    dest, mod = c.overlay('adapter')
    c.link(dest,mod)
    install.apply(mod)
    entries=sorted(set(re.findall(r'lo_abi::(lo_gate_\w+)\(',mod.read_text())))
    with mod.open('a') as f:
        f.write(Path('oracle/adapter/contract.rs').read_text())
    abi = mod.with_name('lo_gate_abi.rs')
    s=abi.read_text()
    for name in entries:
        marker = 'pub fn '+name+'('
        assert s.count(marker)==1
        start=s.index('{',s.index(marker))+1
        bypass=f'''
    #[cfg(test)]
    if std::env::var("LOOP_GATE_BYPASS").as_deref()==Ok("{name}") {{
        return Ok(Default::default());
    }}
'''
        s=s[:start]+bypass+s[start:]
    abi.write_text(s)
    return dest, entries


def contract(c,dest,entries):
    args=c.cargo+['--lib','--','--exact','gate::lo_gate_contract']
    env=dict(CARGO_TARGET_DIR=str(c.work/'target-adapter'))
    assert '1 passed' in c.run(args,cwd=dest,**env)
    refused=[]
    for name in entries:
        log=c.run(args,cwd=dest,**env,LOOP_GATE_BYPASS=name,reject=True)
        assert 'gate::lo_gate_contract ... FAILED' in log and '1 failed' in log,name
        refused.append(name)
    return refused


def run(c, control=None):
    if control is None:
        control=originals.suite(c.tree,c.work,'control',c.commands)
    dest,entries=prepare(c)
    bypasses=contract(c,dest,entries)
    actual=originals.suite(dest,c.work,'adapter',c.commands)
    assert actual==control,{n:(control.get(n),actual.get(n)) for n in set(actual)|set(control)
                            if control.get(n)!=actual.get(n)}
    return dict(counts_each=dict(collections.Counter(actual.values())),cases=actual,
                bypasses=bypasses,dependent=None)
