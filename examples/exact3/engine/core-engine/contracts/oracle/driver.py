"""Preserve the stock fixture failure and compare regenerated runs separately."""
from pathlib import Path
import hashlib
import re
import shutil
import subprocess
import harness as h

configs={'portable':[], 'select':['exact_native','exact_typography','exact_canvas_images','exact_select_control']}


def launch(config,label,*args,refusal=False):
    flags=configs[config]
    env=dict(h.env,RUSTFLAGS=' '.join('--cfg '+f for f in flags))
    cmd=['cargo',args[0],'--offline','--locked','-p','exact-core-engine','--features','development',*args[1:]]
    print(config,label,*cmd,flush=True)
    file=h.work/(config+'-'+label+'.log')
    with file.open('w') as stream:
        run=subprocess.run(cmd,cwd=h.tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    return check(config, file.read_text(), cmd, run.returncode, refusal)


def check(config,log,cmd,exit_code,refusal):
    import roster
    record=dict(command=' '.join(cmd),cfg=configs[config],exit=exit_code)
    if refusal:
        marker='error[E0063]: missing field `clipboard` in initializer of `Links`'
        assert exit_code==101 and marker in log and 'core-link/tests/fixtures/body.expr:1:1' in log, log[-1200:]
        assert re.findall(r'^error\[(E\d+)',log,re.M)==['E0063']
        record['diagnostic']=marker
    elif cmd[1]=='run':
        assert exit_code==0,log[-1500:]
    else:
        helpers='--lib' in cmd
        expected=roster.support(config) if helpers else roster.cases(config)
        results=re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',log,re.M)
        assert len(results)==len(expected) and set(dict(results))==set(expected),log[-1600:]
        failed=sorted(name for name,status in results if status=='FAILED')
        record.update(passed=len(results)-len(failed),failed=failed)
        if config=='select' and not helpers:
            assert failed==Path('oracle/native-failures.txt').read_text().splitlines() and exit_code==101
            location='engine/core-engine/tests/contract.rs:62:52'
            reason='called `Option::unwrap()` on a `None` value'
            panics=re.findall(r"^thread '(\S+)' (?:\(\d+\) )?panicked at (.*):\n(.*)$",log,re.M)
            assert sorted(panics)==[(name,location,reason) for name in failed],panics
            record.update(location=location,diagnostic=reason)
        else:
            assert exit_code==0 and not failed,log[-1500:]
    return record


fixture=Path('engine/core-link/tests/fixtures/body.expr')


def regenerate(config):
    examples=h.tree/h.package/'examples'
    examples.mkdir(exist_ok=True)
    shutil.copy('../oracle/regen.rs',examples/'ce_regen.rs')
    info=launch(config,'generate','run','--example','ce_regen')
    log=(h.work/(config+'-generate.log')).read_text()
    generated=log[log.index('exact_core_plan::Links {'):]
    stock=(h.rust/fixture).read_bytes()
    addition=b'    clipboard: None,\n'
    assert generated.encode().count(addition)==1
    assert generated.encode().replace(addition,b'')==stock
    info.update(stock=hashlib.sha256(stock).hexdigest(),
                generated=hashlib.sha256(generated.encode()).hexdigest(),added=addition.decode())
    (h.tree/fixture).write_bytes(generated.encode())
    return info
