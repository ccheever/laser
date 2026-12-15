"""Isolate the seeds in the ignored hourly schedule after its first panic.

These extra cases use the original map_schedules and sqlite_schedules,
including the original assertions. Neither set of tests is edited.
"""
import json
import os
from pathlib import Path
import re
import subprocess

s = Path(os.environ['S'])
cmd = ('cargo test --offline --locked --release -p exact-collection --test seed_replay '
       '-- replay::individual::case_ --show-output --test-threads=1')


def harness(tests):
    original = (tests/'model/window_schedules.rs').read_text()
    body = original.split('fn generated_window_hourly() {',1)[1].split('\n}',1)[0]
    ranges = re.findall(r'(map|sqlite)_schedules\((\d+)\.\.(\d+), (\d+)\);', body)
    assert len(ranges) == 2
    out = ['include!("acceptance.rs");', 'mod replay {', 'include!("model/window_candidate.rs");',
           'mod individual {', 'include!("model/window_schedules.rs");']
    names = []
    for backend, start, end, count in ranges:
        for n in range(int(start),int(end)):
            name = f'case_{backend}_{n:03d}'
            names.append(name)
            out.append(f'#[test] fn {name}() {{ {backend}_schedules({n}..{n+1}, {count}); }}')
    out += ['}', '}']
    return '\n'.join(out), names


def run(root):
    tests = root/'store/collection/tests'
    contents, names = harness(tests)
    path = tests/'seed_replay.rs'
    assert not path.exists()
    log = s/(root.name+'-hourly.log')
    try:
        path.write_text(contents)
        with log.open('w') as f:
            proc = subprocess.run(cmd.split(),cwd=root,stdout=f,stderr=subprocess.STDOUT)
    finally:
        path.unlink()
    text = log.read_text()
    results = dict(re.findall(r'^test replay::individual::(case_\w+) \.\.\. (ok|FAILED)$',text,re.M))
    assert sorted(names)==sorted(results),text[-1000:]
    assert (proc.returncode==0)==('FAILED' not in results.values())
    sections = re.split(r'^---- replay::individual::(case_\w+) stdout ----\n',text,flags=re.M)
    outputs = dict(zip(sections[1::2],sections[2::2]))
    assert set(outputs)==set(names)
    answers = {}
    for name in names:
        block = outputs[name]
        if results[name]=='ok':
            answers[name] = re.search(r'^seed \d+: .*compared publications$',block,re.M)[0]
        else:
            answers[name] = [line.strip() for line in block.splitlines()
                             if line.strip().startswith(('assertion ', 'left:', 'right:', 'window schedule seed '))]
            assert answers[name],block[:1000]
    failed = [name for name in names if results[name]=='FAILED']
    print(root.name, len(names)-len(failed),'successful,',len(failed),'failed',flush=True)
    return answers, failed


def replay():
    original, original_failures = run(s/'stock')
    adapter, adapter_failures = run(s/'adapter')
    different = sorted(k for k in original if original[k]!=adapter[k])
    summary = dict(command=cmd, cases=len(original), stock_failures=original_failures,
                   adapter_failures=adapter_failures, differences=different,
                   failed_cases={k:original[k] for k in original_failures},
                   mismatches={k:[original[k],adapter[k]] for k in different})
    Path('oracle/hourly.json').write_text(json.dumps(summary,indent=2)+'\n')
    assert not different and original_failures==adapter_failures
    return summary


if __name__=='__main__':
    replay()
