"""Check actual engine exchanges and the two direct scene producer cases."""
import fcntl
import json
import os
from pathlib import Path
import shutil
import sys
import traceback
import cases
import inputs
import direct
import packing
import harness as h
import replay_cases as turns

home = Path.cwd()
sys.path.insert(0,str(home.parent/'oracle'))
os.chdir(home.parent)
try:
    import check as c
finally:
    os.chdir(home)


def replay_all(configs, packs, commit=False):
    dispatch = {}
    for config in configs:
        names=cases.roster(config)
        producers=packing.NAMES if config!='portable' else packing.NAMES[:1]
        for name in producers:
            assert names.pop(name)=='scroll_allocation'
        if config!='portable':
            for name in direct.NAMES:
                assert names.pop(name) in ('scroll_edge','pull_to_refresh')
        if config=='native':
            # iOS-only admission fails before dispatch with the AppKit selector.
            # The same case must have reached dispatch in the standard native run.
            assert cases.SHEET in dispatch['standard']
            assert names.pop(cases.SHEET)=='audit_p2p3_regressions'
        dispatch[config]=names
    tape,scroll,roster=inputs.harvest(dispatch)
    path=h.work/'packing.jsonl'
    path.write_text(packing.vector(packs))
    result=dict(dispatch=turns.verify(tape),motion=inputs.verify(scroll),
                packing=packing.verify(packs),roster=roster)
    for data in (tape,scroll,path):
        dest=Path('oracle')/data.name
        if commit:
            shutil.copyfile(data,dest)
        assert data.read_bytes()==dest.read_bytes(),data.name
    return result


def validate(integration):
    for config in cases.configs:
        result=integration[config]
        assert result['inputs']==result['original']==result['adapted'],result
        if config=='native':
            assert result['original']['failed']==[cases.SHEET]
        else:
            assert result['original']['exit']==0


def main():
    c.report.update(mode='scroll',compiler_sha256=c.compiler_hash(),integration={})
    c.check_pins()
    c.report['rustc']=c.run('rustc','--version',cwd=c.rust).strip()
    assert c.report['rustc'].startswith('rustc 1.100.1 ')
    h.reset()
    integration=c.report['integration']
    for config in cases.configs:
        integration[config]={'original':cases.launch(config,'original')}
    h.prepare(False)
    inputs.install(False)
    packs=[]
    for config in cases.configs:
        rows=h.work/(config+'-inputs')
        if rows.exists():
            shutil.rmtree(rows)
        rows.mkdir()
        h.env['CE_TURNS']=str(rows)
        integration[config]['inputs']=cases.launch(config,'inputs')
        data,info=packing.capture(config)
        packs.extend(data)
        integration[config]['packing']=info
    raw,info=direct.capture('standard')
    integration['standard']['link_and_lower']=info
    assert raw.read_bytes()==Path('oracle/direct.jsonl').read_bytes()
    c.build('dispatch',turns.kernel()+inputs.kernel())
    c.report['rungs'][2]=replay_all(cases.configs,packs)
    c.report['rungs'][2]['link_and_lower']=direct.verify(raw)
    h.prepare(True)
    inputs.install(True)
    for config in cases.configs:
        integration[config]['adapted']=cases.launch(config,'adapted')
    validate(integration)
    c.check_pins()
    c.report['passed']=True


if __name__=='__main__':
    with (h.work/'lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        try:
            main()
        except Exception:
            c.report['error']=traceback.format_exc()[-3000:]
            raise
        finally:
            Path('evidence.json').write_text(json.dumps(c.report,indent=2)+'\n')
