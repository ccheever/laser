"""Build K independently, query the pinned Rust bodies and compare their answers."""
import providers, fifo
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
report = dict(host=platform.platform(), compiler=os.environ['K_PIN'],
              rust_pin=os.environ['EXACT3_PIN'], commands=[])

def run(args, cwd=work, rung=0, negative=False, env=None):
    args = list(map(str,args))
    cmd = ' '.join(args).replace(laser,'$LASER').replace(str(root),'$PORT').replace(str(work),'$TMPDIR')
    cmd = cmd.replace(os.environ.get('RUST_TREE','/unused/'),'$RUST_TREE')
    if args[0]=='rustc' and '--extern' in args:
        cmd = cmd.split('--extern')[0]+'[Cargo artifacts]'
    row = dict(command=cmd,rung=rung)
    print(cmd, flush=True)
    report['commands'].append(row)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env)
    row['exit'] = p.returncode
    if (p.returncode==0)==negative:
        print(p.stdout[-2000:],p.stderr[-4000:])
        raise RuntimeError(cmd)
    return p.stdout

def section(path, start, stop):
    s=Path('vendor',path+'.lsrk').read_text()
    i=s.index(start)
    return s[i:s.index(stop,i)]

def source():
    return '\n'.join([
        section('engine/origin-state/time','const OS_MAX_CLOCK','const OS_SEED'),
        section('engine/origin-state/time','pub fn os_clock','@export_abi'),
        Path('vendor/engine/origin/types.lsrk').read_text(),
        section('engine/origin/links','fn eo_from_bits','// Plan facts'),
        section('engine/origin/links','pub fn eo_unbits','// Digests'),
        section('apple/links','pub fn apple_links_select','// BorderGrid'),
        Path('vendor/apple/links.lsrk').read_text().split('// Probe the plan')[1].split('\n',1)[1],
        section('store/file-host/native/native','pub fn fh_partition_segment','@export_abi'),
        Path('lib.lsrk').read_text(),
        Path('collection.lsrk').read_text(),
        section('base/text','pub fn base_scalar','// Case data'),
        providers.presentation(),
        Path('location.lsrk').read_text(),
        Path('types.lsrk').read_text(),
        Path('queue.lsrk').read_text(),
        Path('presentation.lsrk').read_text(),
        Path('attempt.lsrk').read_text(),
        Path('directory.lsrk').read_text(),
        Path('clock.lsrk').read_text()
    ])

def build(src):
    file=work/'queue.lsrk'
    file.write_text('\n'.join(Path(f+'.lsrk').read_text() for f in ('types','queue','owner')))
    if (work/'qabi').exists(): shutil.rmtree(work/'qabi')
    q=json.loads(run([laser,'build',file,'--owner','AoQueue','--release','--lean','--emit-abi',work/'qabi',
                      '--static-lib',work/'libqueue.a','--json'],rung=1))
    assert q['verification_mode']=='lean4'
    a=q['lean_ir']['approved']
    report['queue_lean']=dict(approved=a,residual=q['lean_ir']['total']-a)
    file=work/'ao.lsrk'
    file.write_text(src)
    abi=work/'abi'
    if abi.exists(): shutil.rmtree(abi)
    b=json.loads(run([laser,'build',file,'--release','--lean','--emit-abi',abi,
                      '--static-lib',work/'libao.a','--json'],rung=1))
    assert b['verification_mode']=='lean4'
    report['lean']=dict(approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'])

def replay(rows,private=True):
    tests=[]
    for i,line in enumerate(rows):
        kind,*a=line.split()
        if kind=='boot':
            expr=f'ao_boot(offset: f64_from_bits({a[0]}), elapsed: f64_from_bits({a[1]}))=={a[2]}'
        else:
            import replay as generator
            tests.append(f'pub fn test_ao_{kind}_{i}() -> bool:\n\t'+generator.case(kind,a)+'\n')
            continue
        tests.append(f'pub fn test_ao_{kind}_{i}() -> bool:\n\treturn {expr}\n')
    if not private: return '\n'.join(tests)
    return '\n'.join(tests)+Path('oracle/presentation.lsrk').read_text()+'\n'+Path('oracle/private.lsrk').read_text()+Path("oracle/queue.lsrk").read_text()

def test(src,negative=False):
    file=work/'ao_tests.lsrk'
    file.write_text(src)
    env=os.environ.copy()
    if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    res=json.loads(run([laser,'test',file,'--json'],rung=2,negative=negative,env=env))
    if negative:
        assert res['failed']>0
        return res['failed']
    assert res['ok'] and res['passed']==src.count('pub fn test_ao_')
    assert set(res['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    report['tests']=res['passed']
    report['arms']=res['arms']

def artifacts(tree,features):
    args=['cargo','test','--locked','--offline','--no-run','--lib','-p','exact-apple-origin','--message-format=json']
    if features: args+=['--features',','.join(features)]
    data=run(args,tree)
    libs={}
    paths=set()
    for line in data.splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for path in item['filenames']:
            if path.endswith(('.rlib','.dylib','.so')):
                libs[item['target']['name']]=Path(path)
                paths.add(Path(path).parent)
    return libs,paths

def overlay(tree,features,additions,adapt=False):
    # Resolve Cargo's actual dependency filenames for each feature selection.
    libs,paths=artifacts(tree,features)
    crate=tree/'apple/origin'
    out=work/'overlay'
    if out.exists(): shutil.rmtree(out)
    shutil.copytree(crate,out)
    for name,addition in additions.items():
        with (out/'src'/name).open('a') as f: f.write('\n'+addition)
    args=['rustc','--test','--edition=2021','--crate-name','exact_apple_origin',out/'src/lib.rs','-o',work/'suite']
    if adapt:
        from adapter.install import install
        install(out,work)
        args+=['-Lnative='+str(work),'-lstatic=ao','-lstatic=queue']
    for feature in features: args+=['--cfg',f'feature="{feature}"']
    for name in re.findall(r'^([\w-]+) = [\{"\d]',(crate/'Cargo.toml').read_text(),re.M):
        name=name.replace('-','_')
        if name in libs: args+=['--extern',name+'='+str(libs[name])]
    for d in sorted(paths): args+=['-L','dependency='+str(d)]
    run(args,cwd=crate,env=dict(os.environ,CARGO_MANIFEST_DIR=str(crate)))
    return work/'suite'

def harvest(tree):
    exe=overlay(tree,[],{'presentation.rs':Path('oracle/view.rs').read_text(),'attempt.rs':Path('oracle/attempt.rs').read_text()+Path('oracle/host.rs').read_text(),'lib.rs':Path('oracle/product.rs').read_text(),'clock.rs':Path('oracle/clock.rs').read_text()})
    log=run([exe,'ao_samples','--nocapture','--test-threads=1'],tree,2,env=dict(os.environ,TZ='UTC-2'))
    rows=re.findall(r'AO (.+)',log)
    assert rows
    path=Path('oracle/vectors.txt')
    if mode=='refresh': path.write_text(''.join(line+'\n' for line in rows))
    assert rows==path.read_text().splitlines()
    return rows

def main():
    src=source()
    if mode in ('view','url'):
        import focus
        return focus.focused(mode,src,replay,test)
    if mode=="fifo": return test(fifo.source())
    if mode=='replay':
        test(src+replay(Path('oracle/vectors.txt').read_text().splitlines()))
        return
    build(src)
    if mode=='build': return
    report["native_owner_rows"]=fifo.owner(work,run)
    if mode=='owner': return
    tree=Path(os.environ['RUST_TREE']).resolve()
    report['rustc']=run(['rustc','--version']).strip()
    if mode=="bench":
        import bench
        return bench.measure(tree,work,run)
    rows=harvest(tree)
    report['vectors']=len(rows)
    suite=src+replay(rows)
    test(suite)
    report['seed_failures']=test(suite.replace('offset+elapsed','offset-elapsed'),True)
    exe=overlay(tree,[],{'attempt.rs':Path('oracle/host.rs').read_text()},True)
    result=run([exe,'--test-threads=2'],tree)
    report['mixed_tests']=int(re.search(r'ok\. (\d+) passed',result).group(1))
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__': main()
