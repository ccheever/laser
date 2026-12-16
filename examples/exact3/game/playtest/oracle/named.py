"""Replay named changes to selected modules, stopping at the first failing vector."""
import json
from pathlib import Path
import re
import sys
from check import focus, joined, laser, native_tests, report, run, tests, work

def sweep(paths):
    body = joined()
    replay = Path("oracle/replay.lsrk").read_text()
    groups = tests(Path("oracle/vectors.txt").read_text())
    path = work / "named.lsrk"
    controls = set()
    refused = {}
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        family, old, new = line.split('\t')
        old, new = (v.replace(r'\n\t','\n\t') for v in (old,new))
        assert body.count(old) == 1,old
        if not any(old in f.read_text() for f in paths):
            continue
        def select(text):
            return focus(text + replay + groups[family], family)
        def first_failure(text):
            names = re.findall(r'^(?:pub )?fn (test_pt_'+family+r'_\w+)\(',text,re.M)
            assert names
            checks = ''.join(f'\tif not {name}(): return {i}\n' for i,name in enumerate(names,1))
            path.write_text(text+'\npub fn pt_verdict() -> u32:\n'+checks+'\treturn 0\n')
            index = int(run(laser,'run',path,'--entry','pt_verdict').strip())
            assert 0 <= index <= len(names)
            return names[index-1] if index else None
        if family not in controls:
            assert first_failure(select(body)) is None
            controls.add(family)
        altered = select(body.replace(old,new))
        failed = first_failure(altered)
        if failed:
            refused[line] = [failed]
        else:
            path.write_text(select(body))
            native_tests(path)
            path.write_text(altered)
            native_tests(path,family)
            refused[line] = report['mutation_failures'][-1]
    (work/'named.json').write_text(json.dumps(refused,indent=2)+'\n')
    print(len(refused),'named faults refused',flush=True)

if __name__ == '__main__':
    sweep(list(map(Path,sys.argv[1:])))
