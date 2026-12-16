"""Each named edit tries its known witness first. Only a miss needs all tests."""
from pathlib import Path
import re
import json
import hashlib

test=re.compile(r'(?m)^pub fn (test_\w+)\(\) -> bool:[^\n]*\n(?:\t[^\n]*\n)*')
def challenges(root, work, src, tests, run, laser, evidence):
    changes=json.loads((root/'mutations.json').read_text())
    targets=json.loads((root/'targets.json').read_text())
    assert len(targets)==len(changes)
    for i,((a,b),names) in enumerate(zip(changes,targets),1):
        assert src.count(a)==1,a
        print(i,a,flush=True)
        reduced=test.sub(lambda m: m[0] if m[1] in names else '',tests)
        assert set(test.findall(reduced))==set(names),names
        mutated=src.replace(a,b,1)
        (work/'mutant.lsrk').write_text(mutated+reduced)
        result=run(laser,'test','mutant.lsrk','--json',reject='first')
        if result['ok']:
            (work/'mutant.lsrk').write_text(mutated+tests)
            run(laser,'test','mutant.lsrk','--json',reject=True)
        evidence['commands'][-1]['change']=[a,b]
    evidence['mutants_refused']=sum('change' in row for row in evidence['commands'])
    assert evidence['mutants_refused']==len(changes)
    evidence['named_inputs_sha256']=hashlib.sha256(b'\0'.join([
        evidence['compiler'].encode(),src.encode(),tests.encode(),
        *(p.read_bytes() for p in sorted(Path('vendor').rglob('*')) if p.is_file()),
        *(p.read_bytes() for p in [Path('rows.lsrk'),root/'targets.json',root/'mutations.json',
                                 root/'negative.py',root/'run.py',root/'join.py',root/'vectors.py'])
    ])).hexdigest()
