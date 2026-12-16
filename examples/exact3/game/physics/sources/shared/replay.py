"""Run the actual multi-file import graph, in this checkout or a sweep copy."""
from pathlib import Path
import sys, json, re, os, tempfile, subprocess, shutil, platform
base=Path(__file__).resolve().parent

def run(module,stage='all'):
    name='check_'+module+'.lsrk'
    src=(base/name).read_text()
    tests=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',src,re.M)
    assert tests and len(set(tests))==len(tests)
    env=dict(os.environ)
    laser=env['LASER']
    dest=Path(env['CARGO_TARGET_DIR']).resolve()/'sources-shared'
    dest.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        d=Path(tmp)
        env['TMPDIR']=tmp
        if platform.system()=='Darwin':
            (d/'ld64.lld').symlink_to(subprocess.check_output(['xcrun','-f','ld'],text=True).strip())
            env['PATH']=tmp+os.pathsep+env['PATH']
        def command(*args):
            p=subprocess.run(args,cwd=d,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if p.returncode: raise SystemExit(p.stdout[:1800] or str(p.returncode))
            return p.stdout
        for p in base.glob('*.lsrk'): shutil.copyfile(p,d/p.name)
        if stage!='native':
            src+='\n@export_abi\npub fn ps_all() -> u32:\n\tfacets fuel\n'
            for i,test in enumerate(tests,1): src+=f'\tif not {test}(): return {i}\n'
            (d/'suite.lsrk').write_text(src+'\treturn 0\n')
            command(laser,'build','suite.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm')
            result=int(command('node',base/'suite.js'))
            if result: raise SystemExit('Wasm failed '+tests[result-1])
        if stage!='fast':
            report=json.loads(command(laser,'test',name,'--json'))
            assert report['ok'] and not report['entry_errors'] and not report['fuel_exhausted']
            assert report['passed']==len(tests) and len(report['entries'])==1
            entry=report['entries'][0]
            assert entry['path']==name and entry['status']=='complete'
            assert tests==[r['name'] for r in entry['tests'] if r['status']=='passed']
            assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
        return tests

if __name__=='__main__':
    print(run(*sys.argv[1:]))
