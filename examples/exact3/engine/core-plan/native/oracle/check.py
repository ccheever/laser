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
    path = Path(env.get('KPORT', '.')) / (name+'-pin')
    return path.read_text().strip() if path.is_file() else env.get(key)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def clean(text):
    for name, path in [('BUILD', work), ('PORT', root), ('RUST_TREE', rust),
                       ('CARGO_TARGET_DIR', target), ('LASER', laser)]:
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


def harness(name, packages):
    cmd=['cargo','build','--offline','--locked','--message-format=json']
    for p in packages:
        cmd+=['-p',p]
    log=run(2,*cmd,cwd=rust)
    libs={}
    paths=set()
    for line in log.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            for path in event.get('filenames',[]):
                if path.endswith(('.rlib','.so','.dylib')):
                    paths.add(Path(path).parent)
                    libs[event['target']['name']]=path
    args=['rustc','--edition=2024',*sorted(f'-Ldependency={p}' for p in paths)]
    for p in packages:
        key=p.replace('-','_')
        args.extend(['--extern',f'{key}={libs[key]}'])
    run(2,*args,oracle/(name+'.rs'),'-o','scan_'+name)
    text=run(2,'./scan_'+name)
    if text!=(oracle/(name+'.tsv')).read_text():
        (work/(name+'.actual')).write_text(text)
        raise ValueError(f'{name} vectors differ from Rust')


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


def replay(name,body,data,edits):
    tests,count=data
    f=name+'_suite.lsrk'
    (work/f).write_text(body+tests)
    run(2,laser,'test',f,vectors=count)
    if mode[0]=='replay': return
    run(1,laser,'verify',f,'--lean')
    n=len(re.findall(r'fn test_cp_\w+\(',tests))
    run(1,laser,'build',f,'--target=wasm32','--release','--lean','-o',name+'.wasm',
        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
    run(2,'node',oracle/'wasm.js',name+'.wasm',n,vectors=count,tests=n)
    for seed,(before,after) in edits.items():
        assert body.count(before)==1,seed
        (work/f).write_text(body.replace(before,after)+tests)
        run(2,laser,'test',f,refusal=True,mutation=seed)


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
            log=run(2,'/usr/bin/time','-f','%M','./bench',arm)
            ns,check,rss=map(int,log.split())
            row[arm]=dict(ns=ns,peak_KiB=rss,checksum=check)
        if i: result['samples'].append(row)
    result['median_ratio']=statistics.median(r['k']['ns']/r['rust']['ns'] for r in result['samples'])
    print(json.dumps(result,indent=2))
    (root/'baseline.json').write_text(json.dumps(result,indent=2)+'\n')


def main():
    from join import dependencies
    words=dependencies(source(['words']))+source(['words'])
    if mode[0]!='replay': library('words',words)
    if mode==['bench']: return bench()
    if mode==['build']: return
    if mode==['slice']:
        leaf()
        run(2,'rustc','--edition=2024','--extern','exact_core_plan=libexact_core_plan.rlib',
            oracle/'words.rs','-o','scan')
        assert run(2,'./scan')==(oracle/'words.tsv').read_text()
    elif mode[0]!='replay': harness('words',['exact-core-plan'])
    replay('words',words,word_suite(),{'separator':('s[i]!=43','s[i]==43'),
           'window':('s[0]==95','s[0]!=95'), 'role':('b"alertdialog"','b"ALERTDIALOG"'),
           'popover':('b"-popover"','b"+popover"'), 'action':('b"hide"','b"show"'),
           'root':('popover and not alert','popover and alert'),
           'close':('not commandfor and hide','commandfor and hide')})


if __name__=='__main__':
    try:
        main()
    except Exception as error:
        report['failure']=clean(str(error))
        print('Retained',work)
        raise
    else:
        shutil.rmtree(work)
    finally:
        if mode in (['all'],['differential'],['slice']):
            (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
