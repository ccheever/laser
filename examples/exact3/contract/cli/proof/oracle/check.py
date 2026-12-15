import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from build import libraries
from join import join
from replay import vectors

root=Path.cwd()
work=Path(os.environ['TMPDIR']).resolve()
tree=Path(os.environ['RUST_TREE']).resolve()
laser=os.environ['LASER']
commands=[]
evidence=dict(host=platform.platform(),compiler_pin=os.environ['K_PIN'],exact3_pin=os.environ['EXACT3_PIN'],commands=commands)
record='--record' in sys.argv
bench='bench' in sys.argv

def clean(s):
    for name,val in [(laser,'$LASER'),(work,'$WORK'),(tree,'$RUST_TREE'),(root,'$PROOF')]:
        s=s.replace(str(name),val)
    return s

def run(rung,name,args,refuse=False):
    cmd=clean(' '.join(map(str,args)))
    if len(cmd)>400 and args[0]=="rustc": cmd="rustc --edition=2024 -O -Cpanic=abort <cargo-artifact-paths> "+" ".join(args[args.index(next(a for a in args if a.endswith(".rs"))):])
    entry=dict(rung=rung,name=name,command=cmd)
    commands.append(entry)
    print(name,flush=True)
    result=subprocess.run(args,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(name+'.log')).write_bytes(result.stdout)
    s=result.stdout.decode(errors='replace')
    entry['code']=result.returncode
    if m:=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',s):
        entry.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if '--json' in args and s.startswith('{'):
        data=json.loads(s)
        for key in ('passed','failed','arms','fuel_exhausted'):
            if key in data: entry[key]=data[key]
    if refuse:
        assert result.returncode!=0 and entry.get('failed',0)>0 and not entry['fuel_exhausted'],s[-900:]
        entry['refused']=True
    elif result.returncode:
        entry['error']=clean(s[-1800:])
        print(entry['error'])
        result.check_returncode()
    return s

def save(name,data):
    target=root/'oracle'/name
    if record: target.write_text(data)
    assert data==target.read_text(),name

def main():
    evidence['rustc']=run(1,'rustc',['rustc','--version']).strip()
    base=Path('vendor/base/text.lsrk').read_bytes()
    published=sorted(Path('../../../base/snapshot').glob('*/text.lsrk'))[-1]
    assert base==published.read_bytes()
    evidence['snapshot']=published.parent.name
    print('base',published.parent.name)
    source=join(root,work)
    run(1,'verify',[laser,'verify','proof.lsrk','--lean'])
    run(1,'native',[laser,'build','proof.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libproof.a'])
    cmd,rustc=libraries(tree,work)
    commands.append(dict(rung=2,name='unmodified crate',command='CARGO_PROFILE_RELEASE_LTO=false '+' '.join(cmd),code=0))
    for f in ['harvest.rs','bench.rs']:
        shutil.copy(root/'oracle'/f,work)
    shutil.copytree(root/'oracle/adapter',work/'adapter',dirs_exist_ok=True)
    shutil.copy(tree/'contract/cli/tests/it/shared_derives.rs',work)
    if bench:
        run(2,'compile_bench',rustc+['bench.rs','-L','.','-lstatic=proof'])
        print(run(2,'bench',['./bench']))
        return
    run(2,'link',rustc+['harvest.rs'])
    save('literals.tsv',run(2,'literals',['./harvest']))
    save('types.tsv',run(2,'types',['./harvest','types']))
    tests=vectors(root)
    (work/'replay.lsrk').write_text(source+tests)
    run(2,'replay',[laser,'test','replay.lsrk','--json'])
    assert commands[-1]['passed']==tests.count('pub fn test_')
    evidence['tests']=commands[-1]['passed']
    print(evidence['tests'],'passed')
    evidence['finished']=True

if __name__=='__main__':
    try: main()
    finally:
        if not bench: Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
