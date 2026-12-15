import json, os, platform, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
D = Path(env['TMPDIR'])
L = env['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
report = dict(compiler_pin=env.get('K_PIN') or env['LASER_PIN'], host=platform.platform(),
              commands=[], failures=[], mode=mode)
def run(*args, fail=False, cwd=None):
    cmd = list(map(str,args))
    desc = shlex.join(cmd)
    for k in ('RUST_TREE','LASER','TMPDIR','CARGO_TARGET_DIR'):
        if env.get(k):
            desc = desc.replace(env[k], '$'+k)
    print(desc,flush=True)
    p = subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    report['commands'].append(dict(command=desc,exit=p.returncode))
    if (p.returncode!=0)!=fail:
        print(p.stdout[-4000:])
        raise RuntimeError(desc+'\n'+p.stdout[-4000:])
    return p.stdout

def harvest():
    tree = Path(env['RUST_TREE'])
    report.update(rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    shutil.copy(tree/'web/src/live_reader.rs',D)
    shutil.copy('oracle/reader.rs',D)
    run('rustc','--edition=2021','-O','--crate-name=exact_markdown','--crate-type=rlib',
        tree/'markdown/src/lib.rs','-o',D/'libexact_markdown.rlib')
    run('rustc','--edition=2021','-O',D/'reader.rs','--extern',
        'exact_markdown='+str(D/'libexact_markdown.rlib'),'-o',D/'reader')
    answers=run(D/'reader')
    file=Path('oracle/prepare.tsv')
    if mode=='record': file.write_text(answers)
    assert file.read_text()==answers, 'Rust reader vectors changed'

def replay():
    tests=''
    for i,row in enumerate(Path('oracle/prepare.tsv').read_text().splitlines()):
        old,size,answer=row.split()
        tests+=f'''
pub fn test_web_active_prepare_{i}() -> bool:
	facets fuel
	var data: FixedArray[u8,16384]=fixed_new()
	for j in 0..<16384: data[j]=7
	let n=web_active_reader_prepare(old: {old}, size: {size}, edit data: data.as_mut_slice())
	if n!={answer}: return false
	for j in 0..<16384:
		var expected: u8=7
		if j>={old} and as_i64(j)<n: expected=0
		if data[j]!=expected: return false
	return true
'''
    return tests

def main():
    if mode in ('record','check'): harvest()
    shutil.copy('../types.lsrk',D)
    src='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    unit=D/'webactive.lsrk'
    unit.write_text(src)
    if mode!='test':
        for target in ['native64','wasm32']:
            result=json.loads(run(L,'verify',unit,'--target='+target,'--lean','--json'))
            assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
            n=result['lean_approved_sites']
            report[target]=dict(approved=n,residual=result['lean_total_sites']-n)
        run(L,'build',unit,'--release','--lean','--emit-abi',D,'--static-lib',D/'libwebactive.a')
        run(L,'build',unit,'--release','--lean','--target=wasm32','-o',D/'active.wasm')
    tests=replay()
    path=D/'replay.lsrk'
    path.write_text(src+tests)
    result=json.loads(run(L,'test',path,'--json'))
    print(result)
    report['three_arm']=result
    report['tests']=tests.count('pub fn test_web_')
    if mode!='test':
        path.write_text(src.replace('size>16384','size>=16384')+tests)
        refused=run(L,'test',path,'--json',fail=True)
        assert 'test_web_active_prepare_3' in refused
        report['mutations']=1
    report['complete']=True
try:
    main()
except Exception as e:
    report['failures'].append(str(e) or repr(e))
    raise
finally:
    output=Path('evidence.json') if mode=='check' else D/(mode+'.json')
    output.write_text(json.dumps(report,indent=2)+'\n')
