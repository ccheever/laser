"""Exercise each production entry with and without its actual K return."""
from pathlib import Path
import collections
import json
import re

from adapter import install
import originals

# First scalar results for the fixed contract, including lengths of the
# Rust strings and the interface codes for the first host operations.
# Entries using protocol codes have no independent Rust ABI function.
projections=dict(passed='true',save='true',
             qualify='true',keep='true',load='true',order='true',receipt='1',reason='1',
             judge='2305',index='18',deps='32',profile='1',queue_size='11',outcome='1',
             message='b"unit-failed: command exited nonzero:".len() as u64',debit='5',remove='1',unreported='1')


def prepare(c):
    observed=json.loads((c.work/'answers.json').read_text())
    answers={**projections,**{k:json.dumps(v) for k,v in observed.items()}}
    dest, mod = c.overlay('adapter')
    c.link(dest,mod)
    install.apply(mod)
    entries=sorted(set(re.findall(r'lo_abi::(lo_gate_\w+)\(',mod.read_text())))
    assert entries==sorted('lo_gate_'+key for key in answers),entries
    with mod.open('a') as f:
        f.write(Path('oracle/adapter/contract.rs').read_text())
    abi = mod.with_name('lo_gate_abi.rs')
    s=abi.read_text()
    for name in entries:
        marker = 'pub fn '+name+'('
        assert s.count(marker)==1
        start=s.index('{',s.index(marker))+1
        end=s.index('    Ok(out_ret)',start)
        expected=answers[name[len('lo_gate_'):]].replace('Duration::','std::time::Duration::')
        before=f"""
    #[cfg(test)]
    let fault = {{
        static SEEN: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
        if std::env::var("LOOP_GATE_ENTRY").as_deref()==Ok("{name}") &&
            !SEEN.swap(true,std::sync::atomic::Ordering::Relaxed) {{
            std::env::var("LOOP_GATE_MODE").unwrap()
        }} else {{String::new()}}
    }};
    #[cfg(test)]
    if fault=="skip" {{ return Ok(Default::default()); }}
"""
        after=f"""
    #[cfg(test)]
    if !fault.is_empty() {{
        let answer={expected};
        assert_eq!(out_ret,answer,"{name} first return");
        // Leave all K writes intact. The caller must observe a wrong
        // scalar even when every byte of every output buffer is correct.
        out_ret=Default::default();
        if fault=="substitute" {{return Ok(answer);}}
    }}
"""
        s=s[:start]+before+s[start:end]+after+s[end:]
    abi.write_text(s)
    return dest, entries


def contract(c,dest,entries):
    target=str(c.work/'target-adapter')
    log=c.run(c.cargo+['--lib','--no-run','--message-format=json'],cwd=dest,CARGO_TARGET_DIR=target)
    exe,=[o['executable'] for o in map(json.loads,log.splitlines()) if o.get('executable')
          and o['target']['name']=='exact_loop' and o['profile']['test']]
    args=[exe,'--exact','gate::lo_gate_contract']
    assert '1 passed' in c.run(args,cwd=dest/'loop')
    refused=collections.defaultdict(list)
    for name in entries:
        for mode in ('skip','poison','substitute'):
            # The return-use check requires failure under poison. Replacing
            # that return with the correct answer makes the contract green,
            # which must be rejected as insensitive to the faulty result.
            log=c.run(args,cwd=dest/'loop',LOOP_GATE_ENTRY=name,LOOP_GATE_MODE=mode,
                      reject=mode!='substitute')
            failed='gate::lo_gate_contract ... FAILED' in log and '1 failed' in log
            if mode=='substitute':
                assert not failed and '1 passed' in log,name
            else:
                assert failed and 'first return' not in log,name
            refused[mode].append(name)
    return dict(skipped=refused['skip'],poisoned=refused['poison'],
                masked_returns=refused['substitute'],
                stock_answers=json.loads((c.work/'answers.json').read_text()),
                protocol_answers=sorted(projections))


def run(c, control=None):
    if control is None:
        control=originals.suite(c.tree,c.work,'control',c.commands)
    dest,entries=prepare(c)
    bypasses=contract(c,dest,entries)
    actual=originals.suite(dest,c.work,'adapter',c.commands)
    assert actual==control,{n:(control.get(n),actual.get(n)) for n in set(actual)|set(control)
                            if control.get(n)!=actual.get(n)}
    return dict(counts_each=dict(collections.Counter(actual.values())),cases=actual,
                entries=len(entries),bypasses=bypasses,dependent=None)
