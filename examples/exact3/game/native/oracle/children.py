"""Attribute calls from worker threads and child executables to one Rust test."""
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
evidence=Path('evidence.json')
proof=json.loads(evidence.read_text())
if not proof['rung3'] or proof['rung3']['packages'][native]['exit']:
    raise SystemExit('Finish the native tests before replaying child processes')
guide=json.loads((target/'native-guide.json').read_text())
proof['rung3']['packages']['exact-game-guide']=guide['stats']
if guide['command'] not in proof['rung3']['commands']:proof['rung3']['commands'].append(guide['command'])
evidence.write_text(json.dumps(proof,indent=2)+'\n')
traces=list(csv.DictReader(Path('oracle/cases.tsv').open(),delimiter='\t'))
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
evidence.write_text(json.dumps(proof,indent=2)+'\n')
if guide['stats']['exit'] or not guide['stats'].get('passed') or not guide['stats']['entries']:
    raise SystemExit('Guide package failed or never called K')
