import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from join import joined, root
from ranges import cases, replay

env=os.environ
work=Path(env['TMPDIR']).resolve()
laser=env['LASER']
vector=root/'oracle/shifts.jsonl'
def run(*cmd, cwd=work, stdin=None):
    print('>', ' '.join(map(str,cmd[:8])), flush=True)
    p=subprocess.run(cmd,cwd=cwd,input=stdin,stdout=subprocess.PIPE,text=True)
    if p.returncode:
        print(p.stdout[-2000:], flush=True)
        raise SystemExit(p.returncode)
    return p.stdout

def compiler(tree,profile):
    args=['cargo','build','--offline','--locked','-p','exact-static-web','--message-format=json']
    if profile: args.append('--release')
    docs=run(*args,cwd=tree)
    (work/'artifacts.jsonl').write_text(docs)
    crates={}
    dirs=set()
    for entry in map(json.loads,docs.splitlines()):
        if entry['reason']=='compiler-artifact':
            for path in entry['filenames']:
                dirs.add(str(Path(path).parent))
                if path.endswith('.rlib'):
                    crates[entry['target']['name']]=path
    flags=['rustc','--edition=2021','-O']
    for d in sorted(dirs):
        flags+=['-L','dependency='+d]
    for name in ('contract_syntax','serde','serde_json','exact_static_web'):
        flags+=['--extern',name+'='+crates[name]]
    shutil.copyfile(tree/'web/src/paint_ranges.rs',work/'paint_ranges.rs')
    return flags

def harvest(tree):
    flags=compiler(tree,False)
    shutil.copyfile(root/'oracle/shift.rs',work/'shift.rs')
    run(*flags,'shift.rs','-o','shift')
    inputs=''.join(json.dumps(row)+'\n' for row in cases(tree))
    data=run('./shift',stdin=inputs)
    if 'record' in sys.argv:
        vector.write_text(data)
    assert data==vector.read_text() and data

def tests(program):
    rows=list(map(json.loads,vector.read_text().splitlines()))
    testfile=work/'tests.lsrk'
    testfile.write_text(program+'\n'.join(replay(rows))+'\n')
    result=json.loads(run(laser,'test',testfile,'--json'))
    print(result,flush=True)
    assert result['ok'] and result['passed'] and len(result['arms'])==3
    return {'vectors':len(rows),'command':'laser test tests.lsrk --json',**result}

def main():
    if 'replay' in sys.argv:
        tests(joined(True))
        return
    run('python3',root.parent.parent/'base/refresh.py',root/'vendor/base')
    (work/'web.lsrk').write_text(joined())
    log=run(laser,'verify','web.lsrk','--lean')
    (work/'verify.log').write_text(log)
    a,n=map(int,re.search(r'LEAN CHECKED .*?([0-9]+)/([0-9]+) sites',log).groups())
    print('Lean',a,n-a)
    if 'build' in sys.argv: return
    tree=Path(env['RUST_TREE']).resolve()
    harvest(tree)
    result=tests(joined(True))
    evidence=dict(compiler=env['K_PIN'],rust=env['EXACT3_PIN'],rustc=run('rustc','--version').strip(),
                  host=platform.system()+' '+platform.machine(),
                  rung1=dict(command='laser verify web.lsrk --lean',approved=a,residual=n-a),
                  differential=result)
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__':
    main()
