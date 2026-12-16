"""Run only this file's fixed tests. Stop on the first wrong result."""
from pathlib import Path
import os, re, subprocess, sys, tempfile
from fault import program

src,tests=program(sys.argv[1])
names=re.findall(r'^(?:pub )?fn (test_\w+)\(\) -> bool:',tests,re.M)
assert names and len(names)==tests.count('fn test_')
calls=''.join(f'\tif not {name}(): return {i}\n' for i,name in enumerate(names,1))
with tempfile.TemporaryDirectory() as tmp:
    file=Path(tmp)/'fast.lsrk'
    file.write_text(src+tests+'\npub fn audit_fixed() -> u32:\n'+calls+'\treturn 0\n')
    result=subprocess.run([os.environ['LASER'],'run',file,'--entry','audit_fixed'],text=True,stdout=subprocess.PIPE)
    if result.returncode or result.stdout.strip()!='0':
        print(result.stdout[-300:])
        sys.exit(1)
