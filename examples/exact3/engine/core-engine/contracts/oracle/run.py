"""Reproduce the two contract builds and compare every test across both bridges."""
import fcntl
import json
import os
from pathlib import Path
import shutil
import sys
import traceback
import admission
import driver
import harness as h
import replay_cases as turns
import roster

home=Path.cwd()
sys.path.insert(0,str(home.parent/'oracle'))
os.chdir(home.parent)
try:
    import check as c
finally:
    os.chdir(home)

suite=['test','--no-fail-fast','--test','contract','--test','column']
helpers=['test','--lib','failure_tests::']
stock=['test','--test','contract']


def observe(cfg,result):
    h.tree=h.work/cfg
    h.reset()
    # Invalidate the binary that included the regenerated fixture.
    os.utime(h.tree/h.package/'src/terminal_companion.rs')
    os.utime(h.tree/h.package/'tests/contract.rs')
    os.utime(h.tree/driver.fixture)
    result['stock']=driver.launch(cfg,'stock',*stock,refusal=True)
    result['fixture']=driver.regenerate(cfg)
    result['regenerated']=driver.launch(cfg,'regenerated',*suite)
    h.prepare(False)
    admission.install(False)
    rows=h.work/(cfg+'-inputs')
    if rows.exists():
        shutil.rmtree(rows)
    rows.mkdir()
    h.env['CE_TURNS']=str(rows)
    result['inputs']=driver.launch(cfg,'inputs',*suite)
    result['support']=driver.launch(cfg,'support',*helpers)
    assert result['inputs']==result['regenerated']


def adapt(cfg,result):
    h.tree=h.work/cfg
    h.prepare(True)
    admission.install(True)
    path=h.tree/driver.fixture
    generated=path.read_bytes()
    path.write_bytes((h.rust/driver.fixture).read_bytes())
    try:
        result['adapted_stock']=driver.launch(cfg,'adapted-stock',*stock,refusal=True)
    finally:
        path.write_bytes(generated)
    result['adapted']=driver.launch(cfg,'adapted',*suite)
    result['adapted_support']=driver.launch(cfg,'adapted-support',*helpers)
    assert result['stock']==result['adapted_stock']
    assert result['inputs']==result['adapted']
    assert result['support']==result['adapted_support']


def replay_all():
    tape,requests,records=admission.harvest(driver.configs)
    for path in (tape,requests):
        assert path.read_bytes()==(Path('oracle')/path.name).read_bytes(),path
    result=dict(dispatch=turns.verify(tape),requests=admission.verify(requests),cases=records)
    for name,row in records.items():
        assert row['dispatch'] or row['requests'],name
    return result


def main():
    c.report.update(mode='contracts',compiler_sha256=c.compiler_hash(),integration={},
                    stock_passed=False,scope='differential with regenerated external fixture')
    c.check_pins()
    c.report['rustc']=c.run('rustc','--version',cwd=c.rust).strip()
    assert c.report['rustc'].startswith('rustc 1.100.1 ')
    integration=c.report['integration']
    for cfg in driver.configs:
        integration[cfg]=dict(cases=roster.cases(cfg),support_roster=sorted(roster.support(cfg)))
        observe(cfg,integration[cfg])
    # Every failing native case must also pass in portable mode.
    assert set(integration['select']['inputs']['failed'])<=set(integration['portable']['cases'])
    c.build('dispatch',turns.kernel()+admission.kernel())
    c.report['rungs'][2]=replay_all()
    for cfg in driver.configs:
        adapt(cfg,integration[cfg])
    c.check_pins()
    c.report['passed']=True


if __name__=='__main__':
    with (h.work/'lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        try:
            main()
        except Exception:
            c.report['error']=traceback.format_exc()[-3000:]
            raise
        finally:
            Path('evidence.json').write_text(json.dumps(c.report,indent=2)+'\n')
