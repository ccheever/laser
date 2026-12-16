"""Run every Cargo test binary against the inventory that governs audits."""
import json, os, shutil, subprocess, sys, re
from pathlib import Path

root=Path(os.environ['RUST_TREE'])
for file in ('Cargo.toml','Cargo.lock'):
    shutil.copy(root/file,file)
suites={}
for line in Path('bins.jsonl').read_text().splitlines():
    msg=json.loads(line)
    if msg['reason']!='compiler-artifact' or not msg['profile']['test'] or not msg['executable']:
        continue
    package=Path(msg['manifest_path']).parent
    name=msg['target']['name']
    suites[name]=(package,msg['executable'])
assert {'exact_op','exact_governs','pieces','record','k_op'}<=suites.keys(),suites
failed=[]
for name,(package,exe) in sorted(suites.items()):
    print('Running',package.name,name,flush=True)
    result=subprocess.run([exe],cwd=package,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout,flush=True)
    failed.extend(name+'::'+x for x in re.findall(r'^test (.+?) \.\.\. FAILED$',result.stdout,re.M))
    assert result.returncode in (0, 101), (name, result.returncode)
    assert (result.returncode == 0) == ('test result: ok.' in result.stdout), name
if failed:
    print('Failed tests:',*failed)
    sys.exit(1)
