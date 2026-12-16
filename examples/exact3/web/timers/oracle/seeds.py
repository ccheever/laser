"""Independent source edits that should change successful output or a diagnostic."""
from pathlib import Path
import os, subprocess

FAULTS = [
    ("turn_work", "turn", "$work.turns++", "$work.turns--"),
    ("turn_work", "turn", "$work.parses++", "$work.parses--"),
    ("turn_work", "turn", "$work.rowVisits++", "$work.rowVisits--"),
    ("clock", "clock", "base_compare(a: src.tail(at).take(hook.len), b: hook)==0", "true"),
    ("clock", "clock", "if action or epoch:", "if action:"),
    ("clock", "handoff", "high=indices[at+1]", "high=0"),
    ("clock", "clock", "2147483647", "2147483646"),
    ("clock", "clock", "requestAnimationFrame(", "requestAnimationFramX("),
    ("clock", "clock", "repeat:true,", "repeat:false,"),
    ("clock", "clock", "frameNow-$clockOrigin", "frameNow+$clockOrigin"),
    ("clock", "clock", "sessionElapsed(){const", "sessionElapsed(){let"),
    ("clock", "clock", "armClock(timing);", "armClock(delay);"),
    ("clock", "clock", "restore exactly one hook", "restore another hook"),
    ("clock", "cold", "r._exactClockOrigin===undefined", "r._exactClockOrigin!==undefined"),
    ("clock", "handoff", "T[i].at-from", "T[i].at+from"),
    ("clock", "requirement", "a timer with wake tolerance", "a timer with jitter"),
    ("clock", "retire", "s: b\"retireFrames();\"", "s: b\"retireFrame();\""),
    ("clock", "action", "ops[2*i]==33", "ops[2*i]==34"),
    ("clock", "interval", "Math.floor(", "Math.ceil("),
    ("wall_time", "admit", "takes no arguments", "takes no argument"),
    ("wall_time", "admit", "has no field", "needs field"),
    ("wall_time", "reads", "ops[op+2]==12", "ops[op+2]==13"),
    ("wall_time", "row", "as_u64(extra[0])+as_u64(j)", "as_u64(extra[0]+j)"),
    ("wall_time", "row", "web_timers_wide(low: 0, high:)", "web_timers_wide(low: 0, high: 0)"),
    ("wall_time", "row", "4294967296", "4294967295"),
    ("wall_time", "row", "this.value=", "this.values="),
    ("wall_time", "row", "'en-US'", "'en-GB'"),
    ("wall_time", "sample", "wallEpoch)>1", "wallEpoch)>2"),
    ("wall_time", "sample", "tags[0]", "tags[1]"),
    ("wall_time", "events", "60000 - Date", "60001 - Date"),
    ("wall_time", "events", "removeEventListener('languagechange'", "addEventListener('languagechange'"),
    ("writer", "turn", "restore the DOM", "restore a DOM"),
]

def seeds(work,stage,clean):
    folder=work/'seeded'
    folder.mkdir(exist_ok=True)
    sources={f.stem:f.read_text() for f in Path('.').glob('*.lsrk')}
    for name,text in sources.items():
        (folder/(name+'.lsrk')).write_text(text)
    stage['commands'].append('python3 -B oracle/mutate.py for each clean control and single edit in oracle/seeds.py')
    rejected=stage['refused']=[]
    controls=set()
    for part,entry,good,bad in FAULTS:
        src=folder/(part+'.lsrk')
        original=sources[part]
        assert original.count(good)==1,good
        env=dict(os.environ,TIMER_PART=part,TIMER_CASE=entry)
        def test():
            return subprocess.run(['python3','-B',Path('oracle/mutate.py').resolve()],
                    cwd=folder,env=env,text=True,capture_output=True)
        if part not in controls:
            control=test()
            assert control.returncode==0,clean(control.stderr[-1500:])
            controls.add(part)
        src.write_text(original.replace(good,bad))
        changed=test()
        src.write_text(original)
        if not changed.returncode or 'AssertionError' not in changed.stderr:
            raise RuntimeError(good+clean(changed.stderr[-1200:]))
        rejected.append([part,entry,good,bad])
        print('refused',good,flush=True)
