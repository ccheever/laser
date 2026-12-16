from pathlib import Path
import os, json, platform, re, subprocess, sys, shlex

assert __debug__
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve()/'server'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
report = dict(host=platform.platform(), commands=[])
def run(*args, cwd=None):
    cmd = shlex.join(list(map(str,args))).replace(laser,'$LASER').replace(str(work),'$WORK')
    print(cmd,flush=True)
    report['commands'].append(cmd)
    result=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE)
    if result.returncode:
        print(result.stdout[:1800],flush=True)
        result.check_returncode()
    return result.stdout

ver = run(laser,'--version')
report['compiler_pin'] = re.search('git=([a-f0-9]+)',ver)[1]
report['rustc'] = run('rustc','--version').strip()
tree = Path(env['RUST_TREE']).resolve()
report['rust_pin'] = run('git','rev-parse','HEAD',cwd=tree).strip() if (tree/'.git').exists() else env['EXACT3_PIN']
assert report['rust_pin']==env['EXACT3_PIN'] and report['compiler_pin']==env['K_PIN']
rust = (tree/'studio/server/src/main.rs').read_text()
def function(name):
    return re.search(r'(?ms)^fn '+name+r'\(.*?^}',rust)[0]+'\n'
def snapshot(name, data):
    p=Path('oracle')/name
    (work/name).write_text(data)
    assert p.read_text()==data, 'inspect '+str(work/name)
src=work/'segments.rs'
src.write_text(function('is_safe_segment')+Path('oracle/segments.rs').read_text())
run('rustc','--edition=2021','-O',src,'-o',work/'segments')
data=run(work/'segments')
snapshot('segments.tsv',data)
cases=data.splitlines()
tests='pub fn test_segments() -> bool:\n'
for row in cases:
    text,value=row.split('\t')
    tests+=f'\tif ss_segment(b"{text}")!={value}: return false\n'
tests+='\treturn true\n'
from join import join
import requests as vectors
raw=join()
reader=work/"reader.rs"
reader.write_text(vectors.reader(rust,function))
run("rustc","--edition=2021","-O",reader,"-o",work/"reader")
http=subprocess.check_output([work/"reader"],input=vectors.corpus(),text=True)
snapshot("requests.tsv",http)
tests+=vectors.replay(http)
source=work/'server.lsrk'
source.write_text(raw)
proof=json.loads(run(laser,'verify',source,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
n=proof['lean_approved_sites']
report['rung1']=dict(approved=n,residual=proof['lean_total_sites']-n)
run(laser,'build',source,'--release','--lean','--emit-abi',work,'--static-lib',work/'libserver.a')
if sys.argv[1:]==['bench']:
    bench=work/'bench.rs'
    bench.write_text(function('is_safe_segment')+Path('oracle/bench.rs').read_text())
    run('rustc','--edition=2021','-Awarnings','-O',bench,'-L',work,'-lstatic=server','-o',work/'bench')
    samples=run(work/'bench')
    print(samples)
    Path('bench.csv').write_text(samples)
    sys.exit()
run('rustc','--edition=2021','-Awarnings','-O','--cfg','compare',reader,'-L',work,'-lstatic=server','-o',work/'compare')
report['generated']=json.loads(run(work/'compare','compare'))
print(report['generated'])
suite=work/'suite.lsrk'
suite.write_text(raw+'\n'+tests)
result=json.loads(run(laser,'test',suite,'--json'))
assert result['ok'] and result['passed']==tests.count('pub fn test_')>0
assert [(e['path'],e['status']) for e in result['entries']]==[(str(suite),'complete')]
assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
report['differential']=dict(segments=len(cases),requests=len(http.splitlines()),tests=result['passed'],arms=result['arms'])
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
