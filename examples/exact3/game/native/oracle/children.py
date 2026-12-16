"""Attribute calls from worker threads and child executables to one Rust test."""
from results import evidence, cases as cases_file, output
import csv
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path

target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust=Path(os.environ['RUST_TREE'])/'game/native/tests'
native='exact-game-native'
proof=json.loads(evidence.read_text())
if not proof['rung3'] or proof['rung3']['packages'][native]['exit']:
    raise SystemExit('Finish the native tests before replaying child processes')
traces=list(csv.DictReader(cases_file.open(),delimiter='\t'))
seen={r['thread'] for r in traces if r['package']==native}
log=(target/(native+'.log')).read_text().replace('$CARGO_TARGET_DIR',str(target))
results={}
for suite in ('default_store','hostless','live','session','turns'):
    path=rust/(suite+'.rs')
    tests=re.findall(r'#\[test\]\s*(?:#\[cfg\(debug_assertions\)\]\s*)?fn (\w+)',path.read_text())
    binary=re.search(r'Running tests/'+suite+r'\.rs \((.*)\)',log)
    if binary is None:continue
    exe=Path(binary[1]).resolve()
    assert target in exe.parents and exe.is_file(),exe
    for case in tests:
        if case in seen:continue
        if f'test {case} ... ok' not in log:continue
        with tempfile.TemporaryDirectory(dir=target,prefix='native_case_') as tmp:
            folder=Path(tmp)/'hits'
            folder.mkdir()
            cmd=[str(exe),'--exact',case]
            proc=subprocess.run(cmd,env=dict(os.environ,TMPDIR=tmp,GN_TRACE=str(folder)),cwd=tmp,
                                stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            assert proc.returncode==0 and '1 passed; 0 failed;' in proc.stdout,proc.stdout
            calls=sorted(p.name for p in folder.glob('gn_*'))
            print(suite,case,len(calls),flush=True)
            results[suite+'.rs/'+case]=dict(
                command=' '.join(cmd).replace(str(target),'$CARGO_TARGET_DIR'),passed=1,entries=calls)
proof['rung3']['isolated_cases']=results
from example_runs import examples
proof['rung3']['examples']=examples(target)
from fallback import check_fallback
proof['rung2']['cursor_retry']=check_fallback()
evidence.write_text(json.dumps(proof,indent=2)+'\n')
