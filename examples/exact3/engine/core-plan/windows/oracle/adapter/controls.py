"""Drive the installed wrappers with the original private fixtures.

Use the independently instrumented bindings from bypass.py. For each
selected binding, substitute an early return, with the assertions and
Rust answer files unchanged.
"""
from pathlib import Path
import os
import shutil
import subprocess as sp

here = Path(__file__).resolve().parent


def audit(work, libs, entries):
    dst = work/'controls'
    dst.mkdir(exist_ok=True)
    shutil.copytree(work/'bypass/abi', dst/'abi', dirs_exist_ok=True)
    for file in ('cases', 'scroll', 'nodes', 'original', 'invalidation', 'geometry',
                 'sum_tree', 'changes', 'identical', 'exclusive', 'lead'):
        shutil.copy(work/(file+'.rs'), dst)
    adapter = (here/'zeroes.rs').read_text()
    zero = Path('oracle/zero.rs').read_text()
    zero = zero.replace('include!("original_zero.rs");',
                        'use std::cell::RefCell; mod zero_abi { include!("abi/zero.rs"); }\n'+adapter)
    (dst/'zero.rs').write_text(zero.replace('set.keys.iter().cloned()', 'set.keys.snapshot()'))

    base = Path('oracle/oracle.rs').read_text()
    base = base.replace('pub mod generations;',
                        'use std::cell::RefCell; mod mount_abi {include!("abi/mount.rs");} pub mod generations;')
    (dst/'owner.rs').write_text(base)
    fixture = (work/'state/list/generations.rs').read_text().split('const SEED:')[1]
    fixture = fixture.replace('let mut m=Mounts{retired:vec![3,4,5,6,7,8,9,10],live:BTreeMap::new()};',
                              '''let mut m=Installed::default();
    for n in 3..=10 { assert!(m.live.0.get_mut().restore(0,false,0,n).unwrap()); }
    let mut m=m.clone();''')
    fixture = fixture.replace('m.live.get(&slot(i)).copied()', 'm.live.get(&slot(i))')
    module = dst/'state/list'
    module.mkdir(parents=True, exist_ok=True)
    (module/'generations.rs').write_text((here/'generations.rs').read_text()+'\nconst SEED:'+fixture)

    for name, lib, path, names, args in [
        ('cases', 'windows', 'cases.tsv', ['cp_windows_view','cp_windows_key'], libs),
        ('scroll', 'windows', 'scroll.txt', ['cp_windows_scroll'], []),
        ('zero', 'zero', 'zero.txt', ['r#send'], []),
        ('owner', 'mount', 'vectors.txt', ['r#'+m for m in
         ['size','read','restore','generation','keep','exchange','walk']], ['--cfg','test']),
    ]:
        cmd=['rustc','--edition=2021',name+'.rs','-L','../abi','-lstatic='+lib]
        sp.run(cmd+args,cwd=dst,check=True)
        expected=Path('oracle',path).read_bytes()
        assert sp.check_output(['./'+name],cwd=dst)==expected, name
        refused=[]
        for method in names:
            p=sp.run(['./'+name],cwd=dst,env=dict(os.environ,CP_SKIP=method),
                     stdout=sp.PIPE,stderr=sp.PIPE,timeout=60)
            if (p.returncode==101 and b'panicked' in p.stderr) or (p.returncode==0 and p.stdout!=expected):
                refused.append(method)
        if name=='cases': cmd.append('$CARGO_ARTIFACTS')
        elif args: cmd.extend(args)
        row=dict(command=' '.join(cmd)+' && ./'+name, adapter=name,
                 fixture=path, bypasses_refused=len(refused), entries=names,exit=int(refused!=names))
        entries.append(row)
        print(row,flush=True)
        assert refused==names,set(names)-set(refused)
