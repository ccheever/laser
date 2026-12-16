"""Rebuild all cases from the test-only fuzz tree on the pinned engine."""
import fcntl
import json
import os
from pathlib import Path
import sys
import traceback
import cases
import harness as h
import replay_cases as replay

home = Path.cwd()
sys.path.insert(0,str(home.parent/'oracle'))
os.chdir(home.parent)
try:
    import check as c
finally:
    os.chdir(home)


def main():
    c.report.update(mode='traces',compiler_sha256=c.compiler_hash(),integration={})
    c.report['files'] = cases.inventory()
    c.check_pins()
    c.report['rustc'] = c.run('rustc', '--version', cwd=c.rust).strip()
    assert c.report['rustc'].startswith('rustc 1.100.1 ')
    h.reset()
    integration=c.report['integration']
    integration['original']=cases.run('original')
    h.prepare(False)
    integration['observed']=cases.run('observed')
    tape=replay.capture(cases.roster())
    assert tape.read_bytes()==Path('oracle/turns.jsonl').read_bytes()
    c.build('dispatch',replay.kernel())
    c.report['rungs'][2]=replay.verify(tape)
    h.prepare(True)
    integration['adapted']=cases.run('adapted')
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
