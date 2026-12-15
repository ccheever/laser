"""Install one selectable early return per ABI entry in the scratch binding.
A positive unmodified test must pass, then fail at the selected boundary.
The original generated binding and native library stay untouched.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def instrument(out):
    base = out/'integrated/game/core/src'
    sources = [base/path for path in ('save.rs', 'save/adopt.rs', 'save/migration.rs')]
    sources.append(Path(__file__).with_name('labels.rs'))
    names = sorted(set(re.findall(r'\b(?:ks|k)::(g[cd]_\w+)\(', '\n'.join(p.read_text() for p in sources))))
    assert names
    abi = (out/'abi/saves.rs').read_text()
    for name in names:
        start = abi.index('pub fn '+name+'(')
        pos = abi.index('{', start)+1
        abi = abi[:pos]+'''
    static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BYPASS.get_or_init(|| {
        match std::env::var("GC_SAVES_FAULT").as_deref() {
            Ok("trace") => {
                eprintln!("SAVE_ENTRY {} {}", "NAME", std::thread::current().name().unwrap_or("-"));
                false
            }
            Ok("NAME") => true,
            _ => false,
        }
    }) { return Err(LaserError::Fail(57901)); }
'''.replace('NAME',name)+abi[pos:]
    (out/'audit.rs').write_text(abi)
    (out/'entries').write_text('\n'.join(names)+'\n')


def check(out):
    names=set((out/'entries').read_text().splitlines())
    required=set(Path(__file__).with_name('entries').read_text().splitlines())
    assert names==required,(required-names,names-required)
    log=(out/'exact-game-core.log').read_text()
    bins = {name:Path(path) for name,path in re.findall(r'Running (?:unittests |tests/)(\S+) \((.+)\)',log)}
    tests = [
        (out/'labels',None),
        (out/'messages_integrated',None),
        (out/'probe_integrated',None),
        (out/'integrated-target/debug/examples/saves_adoption',None),
        (bins['suite.rs'],['save_loading::','save_evolution_017::','inspect::','compact','migration']),
        (bins['src/lib.rs'],['save::resource_work::']),
        (bins['content.rs'],[]),
        (bins['suite.rs'],['autosave_019::','content_initialisers::','held_move']),
    ]
    tests.extend((p,[]) for p in sorted(out.glob('extra_*')) if p.is_file() and os.access(p,os.X_OK))
    proofs={}
    for binary, filters in tests:
        if names==proofs.keys():
            break
        command=[str(binary)]
        if filters is not None:
            command+=['--test-threads=1','--nocapture',*filters]
        positive=subprocess.run(command,env=dict(os.environ,GC_SAVES_FAULT='trace'),capture_output=True,check=True)
        if filters is None:
            reference={'labels':'labels.rs','messages_integrated':'messages.tsv',
                       'probe_integrated':'probe_stock.tsv','saves_adoption':'routes.tsv'}[binary.name]
            assert positive.stdout==(out/reference).read_bytes()
        for name,case in re.findall(r'SAVE_ENTRY (\w+) (\S+)',positive.stderr.decode()):
            if name in proofs:
                continue
            args=[str(binary)]
            if filters is not None:
                args+=['--exact',case,'--test-threads=1']
                control=subprocess.run(args,capture_output=True,check=True)
                assert b'1 passed' in control.stdout,(args,control.stdout)
            negative=subprocess.run(args,env=dict(os.environ,GC_SAVES_FAULT=name),capture_output=True)
            assert negative.returncode and b'Fail(57901)' in negative.stdout+negative.stderr,(name,args,negative.stdout,negative.stderr)
            proofs[name]=[binary.name.split('-')[0],case]
            print('rejected',name,case,flush=True)
    assert names==proofs.keys(),sorted(names-proofs.keys())
    (out/'bypass.json').write_text(json.dumps(proofs,sort_keys=True,indent=2)+'\n')


if __name__=='__main__':
    {'instrument':instrument,'check':check}[sys.argv[1]](Path(sys.argv[2]))
