"""Run selective release sweeps in scratch and bind retained results to their inputs."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

group=Path(sys.argv[1])
local=group/'oracle'
out=Path(os.environ['CARGO_TARGET_DIR'])/'forma-audit-export'
out.mkdir(exist_ok=True,parents=True)
# The shared probe generator loads check.py but never opens a source tree.
os.environ.setdefault('RUST_TREE',str(out/'no-rust'))
modules=sorted(group.glob('*.lsrk'))
script=Path('oracle/group_audit.py')


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def identity():
    probe=subprocess.check_output([sys.executable,'oracle/group.py','export','probe-source'])
    paths=[*modules,local/'replay.lsrk',local/'boundaries.lsrk',local/'export.txt',
           local/'focused.py',local/'audit-closure',local/'mutation-audit.tsv',local/'mutation-audit.json',
           group/'mutation-survivors.tsv',script,Path(__file__).relative_to(Path.cwd()) if Path(__file__).is_absolute() else Path(__file__)]
    paths.extend(Path('oracle')/p for p in ['group.py','production.py','providers.py','faults.py','design.py'])
    paths.extend(Path('.').glob('**/vendor/**/*.lsrk'))
    return dict(compiler_pin=os.environ['K_PIN'],probe_sha256=digest(probe),
                inputs={str(p):digest(p.read_bytes()) for p in sorted(paths)})


lock=local/'mutation-inputs.json'
args=sys.argv[2:]
if args==['recorded']:
    assert json.loads(lock.read_text())['current']==identity(),'mutation input drift'
elif args==['collect']:
    pass
else:
    if not args:
        previous=json.loads(lock.read_text())["current"]
        current=identity()
        args=[p.stem for p in modules if current['inputs'][str(p)]!=previous['inputs'].get(str(p))]
        if not args:
            assert current==previous,'name the modules whose tests or shared dependencies changed'
            print('unchanged sweep inputs')
            args=['recorded']
        sys.argv[2:]=args
    assert set(args)<={p.stem for p in modules} or args==['recorded']
# The shared release probe already compares the complete committed vector set.
# Run it first, then demand a complete three-arm replay on a surviving fault.
code=script.read_text()
start=code.index('source = ')
code=code[:start]+"source = ''\n"+code[code.index('modules = ',start):]
code=code.replace('module = path.read_bytes()',r"module = re.sub(rb'(?m)^from .*\n',b'',path.read_bytes())")
code=code.replace("(folder / path).write_bytes(module)","(folder / path).write_bytes(path.read_bytes())")
code=code.replace("Path(sys.argv[1]).read_bytes()",r"__import__('re').sub(rb'(?m)^from .*\\n',b'',Path(sys.argv[1]).read_bytes())")
mark="p=Path('probe.lsrk')"
assert code.count(mark)==1
code=code.replace(mark, "import resource\nresource.setrlimit(resource.RLIMIT_CPU,(15,16))\n"+mark)
code=code.replace('"--jobs", "1"', '"--jobs", "2"')
code=code.replace('"--run", cmd,','''"--fast", fast, "--run", cmd+' && python3 parity.py',''')
code=code.replace("cmd = source + 'python3 driver.py ' + str(path)",'''cmd = source + 'python3 driver.py ' + str(path)
            from focused import focused
            fast=cmd
            if focused(path,probe,folder):
                (folder/'fast.py').write_text(script.replace("'before'","'fast_before'").replace("'after'","'fast_after'"))
                fast=cmd.replace("driver.py","fast.py")
            (folder/'parity.py').write_text("""import subprocess,json,os
p=subprocess.check_output([os.environ['LASER'],'test','probe.lsrk','--json','--native-timeout-ms','3600000'])
r=json.loads(p)
assert r['ok'] and r['passed']>0 and not r['fuel_exhausted'] and not r['entry_errors']
assert len(r['entries'])==1 and r['entries'][0]['status']=='complete'
""")''')
code=code.replace("folder = Path('.')","raise ValueError('source not included verbatim',path)")
# A collection produces candidate tables only. Publication is a separate review.
for name in ['mutation-audit.tsv','mutation-audit.json']:
    code=code.replace('open(group / "oracle/'+name+'", "w")','open(out / "'+name+'", "w")')
    code=code.replace('(group / "oracle/'+name+'").write_text','(out / "'+name+'").write_text')
exec(compile(code,str(script),"exec"),{'__name__':'__main__'})

if args==['collect']:
    entry=identity()
    for suffix in ['json','tsv']:
        name='mutation-audit.'+suffix
        entry['inputs'][str(local/name)]=digest((out/name).read_bytes())
    (out/'inputs.json').write_text(json.dumps(entry,indent=2)+'\n')
