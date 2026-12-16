import csv, hashlib, json, os, platform, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
tree = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'queue'
laser = os.environ['LASER']
args = sys.argv[1:]
rows = list(csv.DictReader(open('coverage.csv')))
files = [r['rust_path'] for r in rows if r['kind']=='test']
commands = []

def run(cmd, cwd=root, **kw):
    commands.append(' '.join(map(str,cmd)).replace(laser, 'laser').replace(str(work),'$WORK').replace(str(tree),'$RUST_TREE'))
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, **kw)
    if p.returncode:
        print(p.stdout[-3000:], file=sys.stderr)
        raise RuntimeError(commands[-1])
    return p.stdout

def overlay(dest):
    dest.mkdir(exist_ok=True, parents=True)
    for f in tree.iterdir():
        if f.name in ['loop','.git','target']: continue
        output = dest/f.name
        if not output.is_symlink(): output.symlink_to(f)
        assert output.resolve()==f.resolve()
    shutil.copytree(tree/'loop', dest/'loop', dirs_exist_ok=True, symlinks=True)
    return dest/'loop'

def kinds():
    dest = work/'reference'
    examples = overlay(dest)/'examples'
    examples.mkdir(exist_ok=True)
    shutil.copy('oracle/kinds.rs', examples)
    src = (tree/'loop/src/queue.rs').read_text()
    (examples/'reference.inc').write_text(src[src.index('fn refusal_kind'):src.index('fn refusal_summary')])
    shutil.copy('oracle/union.rs',examples/'unions.inc')
    union='use std::collections::BTreeMap;\n'+src[src.index('fn check_union_lines'):src.index('fn revision_text')]
    with (examples/'reference.inc').open('a') as fp: fp.write(union)
    (work/'union.inc').write_text(union)
    vectors=Path('oracle/union.jsonl')
    fresh=run(['cargo','run','--quiet','--offline','--locked','-p','exact-loop','--example','kinds','--','union'],dest)
    if args==['capture']: vectors.write_text(fresh)
    assert vectors.read_text()==fresh
    return run(['cargo','run','--quiet','--offline','--locked','-p','exact-loop','--example','kinds','--',*[tree/f for f in files]],dest)

def literal(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in [34,92] else '\\x%02x'%b for b in s.encode())+'"'

def replay():
    data = [json.loads(line) for line in Path('oracle/kinds.jsonl').read_text().splitlines()]
    lines = ['pub fn test_lo_queue_kinds() -> bool:']
    for s,k in data:
        lines.append(f'\tif lo_queue_kind({literal(s)})!={k}: return false')
    lines.append('\treturn true')
    cases=[json.loads(x) for x in Path('oracle/union.jsonl').read_text().splitlines()]
    for i,(parts,answer) in enumerate(cases):
        a,b,c=[len(''.join(parts[:j]).encode()) for j in [1,2,3]]
        lines.extend([f'pub fn test_lo_queue_union_{i}() -> bool:', '\tvar d: FixedArray[u8,512]=fixed_new()',
            f'\tlet n=lo_queue_union(pool: {literal("".join(parts))}, a: {a}, b: {b}, c: {c}, edit dst: d.as_mut_slice())',
            f'\tlet expected={literal(answer)}','\treturn n==as_u64(expected.len) and d.as_slice().eq_at(0,expected)'])
    return '\n'.join(lines)+'\n', len(data)+len(cases)

def stage(dest):
    dest.mkdir(exist_ok=True,parents=True)
    for f in Path('vendor/base').glob('*.lsrk'): shutil.copy(f,dest)
    shutil.copy(Path(os.getenv('QUEUE_SHARED','..'))/'types.lsrk',dest)
    shutil.copy(Path(os.getenv('QUEUE_SHARED','..'))/'shared/tree_digest.lsrk', dest)
    body='\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines()).splitlines()
    modules=['base/fields','base/number','base/text','toml/reader','toml/position','toml/diagnostic']
    joined='\n'.join(x for m in modules for x in Path('vendor/'+m+'.lsrk').read_text().splitlines() if not x.startswith('from "'))
    (dest/'base.lsrk').write_text(joined+'\n')
    # In the joined graph process provides base_quote. Build its three
    # byte-identical snapshot fragments without process effects here.
    json_code=['from "base.lsrk" import BaseJsonStep, base_validate, base_scalar, base_encode_scalar, base_display']
    for name in ['radix','pull','json']:
        json_code.extend(x for x in Path('vendor/base/'+name+'.lsrk').read_text().splitlines() if not x.startswith('from "'))
    (dest/'process.lsrk').write_text('\n'.join(json_code)+'\n')
    imports={}
    for line in body:
        if line.startswith('from "'):
            mod,names=line.split(' import ')
            if mod.split('"')[1] in ('reader.lsrk','diagnostic.lsrk','text.lsrk'): mod='from "base.lsrk"'
            imports.setdefault(mod,[]).append(names)
    src='\n'.join([m+' import '+', '.join(names) for m,names in imports.items()]+[x for x in body if not x.startswith('from "')])+'\n'
    (dest/'queue.lsrk').write_text(src)
    from traces import traces
    tests,n=replay()
    from fixtures import observed
    tests+=traces()+observed()[0]
    payload=Path('oracle/payload.lsrk').read_text()
    tests=payload if args==['payload-fast'] else tests+payload
    (dest/'tests.lsrk').write_text(src+'\n'+tests)
    return n

def test(dest):
    r=json.loads(run([laser,'test','tests.lsrk','--json'],dest))
    assert r['ok'] and r['passed'] and r['failed']==r['entry_errors']==0
    assert len(r['entries'])==1 and r['entries'][0]['status']=='complete'
    assert len(r['arms'])==3 and r['entries'][0]['path'].split('/')[-1]=='tests.lsrk'
    assert len(r['entries'][0]['tests'])==r['passed']
    assert all(t['status']=='passed' for t in r['entries'][0]['tests'])
    return r['passed']

def build(dest):
    evidence={}
    for name, flags in [('native',['--static-lib','libqueue.a','--emit-abi','abi']),('wasm32',['--target=wasm32','-o','queue.wasm'])]:
        r=json.loads(run([laser,'build','queue.lsrk','--lean','--release','--json',*flags],dest))
        assert r['ok'] and r['verification_mode']=='lean4'
        evidence[name]=dict(approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    return evidence

def probes(dest):
    src=(tree/'loop/src/queue.rs').read_text()
    ks=Path('oracle/kinds.rs').read_text()
    (dest/'reference.inc').write_text(src[src.index('fn refusal_kind'):src.index('fn refusal_summary')]+
        (work/'union.inc').read_text()+ks[ks.index('fn kind'):ks.index('include!("unions.inc")')])
    shutil.copy('oracle/probes.rs',dest)
    run(['rustc','--edition=2021','-Awarnings','-O','probes.rs','-L','.','-lstatic=queue'],dest)
    if args==['bench']:
        memory={}
        for mode in ('rust','k'):
            commands.append('./probes '+mode)
            p=subprocess.Popen(['./probes',mode],cwd=dest,stdout=subprocess.PIPE)
            pid,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert not p.returncode and p.stdout.read().splitlines()[-1]==b'600000'
            memory[mode]=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
        print('peak RSS bytes',memory)
        Path('oracle/memory.json').write_text(json.dumps(memory,indent=2)+'\n')
        data=run(['./probes','bench'],dest)
        print(data)
        Path('oracle/bench.csv').write_text(data)
        return
    n=int(run(['./probes'],dest))
    assert n>=1000000
    return n

def main():
    if not __debug__: raise RuntimeError('Enable Python assertions')
    if args==['iterate']:
        import fuzz
        dest=work/'build'
        stage(dest)
        print(build(dest),test(dest))
        print(fuzz.generated(4096))
        return
    if args in (['fault'],['payload-fast']):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            dest=Path(tmp)
            stage(dest)
            tests=(dest/'tests.lsrk').read_text().count('pub fn test_lo_queue_')
            run([laser,'build','tests.lsrk','--lean','--dev','--target=wasm32','-o','tests.wasm'],dest)
            run(['node','oracle/wasm.js',dest/'tests.wasm',str(tests)])
        return
    pin=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN']
    ev=dict(group='queue',host=platform.platform(),exact3=pin,laser=run([laser,'--version']).strip(),rustc=run(['rustc','--version']).strip(),commands=commands)
    assert os.environ['K_PIN'] in ev['laser']
    toolchain=(tree/'rust-toolchain.toml').read_text().split('channel')[1].split('"')[1]
    assert ev['rustc'].startswith('rustc '+toolchain+' ')
    for row in rows:
        assert int(row['rust_lines'])==len((tree/row['rust_path']).read_bytes().splitlines())
    if args==['harvest']:
        import suite
        suite.suite('observe')
        for name in ['runs','gates']: shutil.copy(work/'observe'/name,root/'oracle'/(name+'.jsonl'))
        return
    fresh=kinds()
    vectors=Path('oracle/kinds.jsonl')
    if args==['capture']: vectors.write_text(fresh)
    assert fresh==vectors.read_text()
    dest=work/'build'
    n=stage(dest)
    ev['rung1']=build(dest)
    ev['rung2']=dict(vectors=n,three_arm_tests=test(dest))
    n=probes(dest)
    if args==['bench']: return
    ev['rung2']['seeded_per_function']=n
    ev['rung3']=dict(claimed=False)
    import audit
    audit.extended(ev)
    if args==['quick']:
        print(ev['rung1'],ev['rung2'])
        return
    commands[:]=[s.replace(str(root),'$GROUP').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR') for s in commands]
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
    print(ev['rung1'],ev['rung2'])

if __name__=='__main__':
    sys.modules['check']=sys.modules[__name__]
    main()
