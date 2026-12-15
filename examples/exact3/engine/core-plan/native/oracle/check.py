"""Rebuild the library from K alone, then compare with pinned Rust."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import tempfile
sys.modules.setdefault("check",sys.modules[__name__])

root = Path.cwd()
oracle = root / 'oracle'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(dir=target, prefix='native_'))
os.environ['TMPDIR'] = str(work)
laser = os.environ['LASER']
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
env = os.environ
os.environ['LASER_CACHE_DIR'] = str(Path(env['LASER_CACHE_DIR']).resolve() / 'native')
mode = sys.argv[1:] or ['all']


def pin(name, key):
    if key in env: return env[key]
    path = Path(env.get('KPORT', '.')) / (name+'-pin')
    if path.is_file(): return path.read_text().strip()
    if name=='compiler' and 'LASER_COMMIT' in env: return env['LASER_COMMIT']
    return env.get(key)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def clean(text):
    for name, path in [('BUILD', work), ('PORT', root), ('RUST_TREE', rust),
                       ('CARGO_TARGET_DIR', target), ('CARGO_TARGET_DIR', env['CARGO_TARGET_DIR']), ('LASER', laser)]:
        text = text.replace(str(path), '$'+name)
    return text


report = dict(compiler=pin('compiler', 'K_PIN'), exact3=pin('exact3', 'EXACT3_PIN'),
              tools={name: sha(env[name]) for name in ('LASER', 'LASER_LEAN_CHECK')},
              host=platform.platform(), rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
              rungs={'1': [], '2': [], '3': []})


def run(rung, *cmd, cwd=work, refusal=False, **facts):
    p = subprocess.run(list(map(str, cmd)), cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT)
    log = p.stdout
    row = dict(command=clean(shlex.join(list(map(str,cmd)))), cwd=clean(str(cwd)),
               exit=p.returncode, **facts)
    report['rungs'][str(rung)].append(row)
    lean = re.search(r'(\d+)/(\d+) (?:CheckIr sites approved by Lean|sites Lean-certified)',log)
    if lean:
        row.update(approved=int(lean[1]), residual=int(lean[2])-int(lean[1]))
    match = re.search(r'(\d+)/(\d+) passed',log)
    if match:
        row.update(passed=int(match[1]), tests=int(match[2]))
    if refusal:
        row['refused']=bool(p.returncode and match and int(match[1])<int(match[2]))
    if (not row['refused'] if refusal else p.returncode):
        row['diagnostic']=clean(log[-2500:])
        print(row['diagnostic'])
        raise RuntimeError(row['command'])
    if lean or match:
        print(row, flush=True)
    return log


def source(names):
    return '\n'.join(Path(n+'.lsrk').read_text() for n in names)+'\n'


def harness():
    import isolated
    cmd=['cargo','test','--offline','--locked','--no-run','--message-format=json',
         '-p','exact-core-plan','-p','exact-core-cost']
    log=run(2,*cmd,cwd=rust)
    libs={}
    paths=set()
    for line in log.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            if event.get('reason')=='build-script-executed':
                if 'exact-core-plan' in event['package_id']: out=Path(event['out_dir'])
                generated=Path(event['out_dir'])/'scene-native.rs'
                if generated.exists(): scene=generated
            for path in event.get('filenames',[]):
                if path.endswith(('.rlib','.so','.dylib')):
                    paths.add(Path(path).parent)
                    libs[event['target']['name']]=path
    (work/'paths.args').write_text(''.join(f'-Ldependency={p}\n' for p in sorted(paths)))
    (work/'isolated.rs').write_text(isolated.source(rust,scene))
    for name in ['words','policies','fixtures','readers']:
        args=['rustc','--edition=2024','@paths.args']
        if name=='readers':
            args+=['--cfg','exact_native','isolated.rs']
        else:
            crates=['exact_core_plan','exact_plan']
            if name=='fixtures': crates+=['contract','exact_core_link']
            for key in crates:
                args.extend(['--extern',f'{key}={libs[key]}'])
            args.append(oracle/(name+'.rs'))
        run(2,*args,'-o','scan_'+name)
        text=run(2,'./scan_'+name)
        report['rungs']['2'][-1].update(vectors=len(text.splitlines()),sha256=hashlib.sha256(text.encode()).hexdigest())
        if text!=(oracle/(name+'.tsv')).read_text():
            (work/(name+'.actual')).write_text(text)
            raise ValueError(f'{name} vectors differ from Rust')

    shutil.copyfile(oracle/'math.rs',work/'math.rs')
    run(2,'rustc','--edition=2024','-O','@paths.args','--extern',f"libm={libs['libm']}",
        '-Lnative=native','-lstatic=native','math.rs')
    log=run(2,'./math',seed='6a09e667f3bcc909')
    report['rungs']['2'][-1]['platform']={
        name:dict(samples=int(n),different=int(d),max_ulp=int(u))
        for name,n,d,u in re.findall(r'^(\w+) (\d+) (\d+) (\d+)$',log,re.M)}
    from visit import dispatch,visit,mounted
    from generate import generate
    dispatch()
    visit(libs,out)
    visit(libs,out,no_std=True)
    generate(libs,scene)
    mounted()


def literal(data):
    return 'b"'+''.join('\\x%02x'%c for c in bytes.fromhex(data))+'"'


def word_suite():
    tests=[]
    for row in (oracle/'words.tsv').read_text().splitlines():
        kind,*values=row.split('\t')
        if kind=='word':
            data,mask=values
            tests.append(f'cp_native_word_mask({literal(data)})=={mask}')
        else:
            assert kind=='root'
            a,b,c,x,y=values
            tests.append(f'cp_native_tables_uikit_refuses_popover_root(popover:{a},alert:{b})=={x} and cp_native_tables_uikit_admits_popover_close(commandfor:{a},hide:{b},target:{c})=={y}')
    return suite('words',tests)


def suite(name,tests):
    result=source(['oracle/'+name])
    for i in range(0,len(tests),8):
        result+=f'\n@export_abi\npub fn test_cp_native_{name}_{i}() -> bool:\n\tfacets fuel\n'
        result+=''.join(f'\tif not ({s}): return false\n' for s in tests[i:i+8])
        result+='\treturn true\n'
    return result,len(tests)


def library(name,body):
    (work/(name+'.lsrk')).write_text(body)
    run(1,laser,'build',name+'.lsrk','--release','--lean','--emit-abi',name,
        '--static-lib',f'{name}/lib{name}.a',source_sha256=sha(work/(name+'.lsrk')))


def replay(name,body,data):
    tests,count=data
    f=name+'_suite.lsrk'
    (work/f).write_text(body+tests)
    run(2,laser,'test',f,vectors=count)
    if mode[0]=='replay': return
    run(1,laser,'verify',f,'--lean')
    n=len(re.findall(r'fn test_cp_\w+\(',tests))
    run(1,laser,'build',f,'--target=wasm32','--release','--lean','-o',name+'.wasm',
        '--wasm-ld-arg','-zstack-size=1048576')
    run(2,'node',oracle/'wasm.js',name+'.wasm',n,vectors=count,tests=n)


def leaf():
    # Build just the unchanged leaf functions at -O3, without LTO on either side.
    src=(rust/'engine/core-plan/src/native_tables.rs').read_text()
    leaf=src[src.index('/// The builder'):src.index('#[cfg(exact_native)]')]
    (work/'leaf.rs').write_text('pub mod native_tables {\n'+leaf+'}\n')
    run(2,'rustc','--edition=2024','-O','--crate-name','exact_core_plan','--crate-type=rlib','leaf.rs')


def bench():
    leaf()
    env['K_BINDINGS']=str(work/'words/words.rs')
    run(2,'rustc','--edition=2024','-O','--extern','exact_core_plan=libexact_core_plan.rlib',
        '-L','words','-lstatic=words',oracle/'bench.rs','-o','bench')
    result={'workload':'appkit_settings_shortcut','calls':300000,'samples':[]}
    for i in range(10):
        row={}
        for arm in (['rust','k','control'] if i%2 else ['control','k','rust']):
            # Execute the external tool via PATH. BSD time prints bytes,
            # GNU time prints KiB. Neither inherits a Python wrapper's RSS.
            if sys.platform=='darwin':
                log=run(2,'time','-l','./bench',arm)
                ns,check=map(int,log.splitlines()[0].split())
                size=re.search(r'(\d+)\s+maximum resident set size',log)
                if not size: raise ValueError(log)
                rss=(int(size[1])+1023)//1024
            else:
                log=run(2,'time','-f','%M','./bench',arm)
                ns,check,rss=map(int,log.split())
            row[arm]=dict(ns=ns,peak_KiB=rss,checksum=check)
        if i: result['samples'].append(row)
    result['median_ratio']=statistics.median(r['k']['ns']/r['rust']['ns'] for r in result['samples'])
    print(json.dumps(result,indent=2))
    (root/'baseline.json').write_text(json.dumps(result,indent=2)+'\n')


def full_suite():
    from vectors import policies,readers,fixtures
    tests,count=word_suite()
    for build in (policies,readers,fixtures):
        body,n=build(literal,suite)
        tests+='\n'+body
        count+=n
    return tests+'\n'+source(['oracle/private']),count


def main():
    from join import dependencies, join, projection
    refresh=Path(env.get('CP_BASE','../../../base'))/'refresh.py'
    log=run(1,'python3','-B',refresh,'vendor/base',cwd=root)
    print(clean(log),flush=True)
    report['rungs']['1'][-1]['snapshots']=clean(log).splitlines()
    if mode[0] not in ('replay','build') and not (rust/'engine/core-plan/src/native_tables.rs').is_file():
        raise ValueError('Set RUST_TREE to the pinned Exact3 workspace')
    if mode in (['bench'],['replay','words']):
        words=dependencies(source(['words']))+source(['words'])
        if mode[0]=='replay': return replay('words',words,word_suite())
        library('words',words)
        return bench()
    if mode not in (['all'],['build'],['replay'],['differential']):
        raise ValueError('usage: ./check.sh [build|replay|differential|bench]')
    if report['rustc'].split()[1]!='1.100.1': raise ValueError(report['rustc'])
    files=[Path(n).stem for n in Path('join.txt').read_text().splitlines() if not n.startswith('vendor/')]
    for i,block in enumerate(projection()):
        if Path(f'vendor/native{i}.lsrk').read_text()!=block: raise ValueError('stale projection')
    body=join(files)
    names=re.findall(r'^(?:pub )?(?:fn|record|sum|const|owner) (\w+)',body,re.M)
    if len(set(names))!=len(names): raise ValueError('duplicate joined name')
    if mode==['replay']: return replay('native',body,full_suite())
    library('native',body)
    if mode==['build']:
        print('ABI',work/'native')
        return
    if not all(report[k] and re.fullmatch('[a-f0-9]{40}',report[k]) for k in ('compiler','exact3')):
        raise ValueError('Supply LASER_COMMIT and EXACT3_PIN')
    harness()
    replay('native',body,full_suite())
    from faults import mutations
    mutations()
    from abi import compare
    compare()
    if mode==['all']:
        from integrate import integrated
        integrated()


if __name__=='__main__':
    try:
        main()
    except Exception as error:
        report['failure']=clean(str(error))
        print('Retained',work)
        raise
    else:
        if mode!=['build']: shutil.rmtree(work)
    finally:
        if mode in (['all'],['differential']):
            (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
