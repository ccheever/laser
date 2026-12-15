"""Preserve actual suite counts even when a later parent trace gate fails."""
from pathlib import Path
import hashlib, json, re


def record(root, folder, initial, paths, output, status):
    summary=dict(initial,joined_files=len(paths),
                 sha256=hashlib.sha256((folder/'combined.lsrk').read_bytes()).hexdigest(),
                 lean=re.search(r'LEAN (\d+/\d+)',output)[1],
                 command='./check.sh joined',parent_exit=status,checks={})
    if status:
        summary['failure']=output.strip().splitlines()[-1]
    for name,pkg in [('integrated','contract-lower'),('dependent','exact-engine-origin')]:
        log=folder/f'{name}.log'
        if not log.exists():continue
        parsed=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log.read_text())
        if not parsed:continue
        totals=[sum(map(int,col)) for col in zip(*parsed)]
        calls=sorted(p.name for p in (folder/f'{name}.calls').iterdir())
        own=[f for f in calls if f.startswith(('cl_control_roles','cl_rows_','cl_theme_inherit'))]
        locales=sorted(p.name for p in (folder/f'{name}.locales').iterdir())
        summary['checks'][pkg]=dict(command='cargo test --offline --locked -p '+pkg,
            passed=totals[0],failed=totals[1],ignored=totals[2],completed=len(calls),
            bindings=own,locale_modules=locales)
    (root/'joined.json').write_text(json.dumps(summary,indent=2)+'\n')
