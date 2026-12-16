import json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
root = Path.cwd()
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve()/'cli'
laser = env['LASER']
tree = Path(env['RUST_TREE']).resolve()
cargo = ['cargo','test','--offline','--locked','-p','exact-loop']

def run(args, cwd=root, **extra):
    p = subprocess.run(args, cwd=cwd, env=dict(env, **extra), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if p.returncode:
        print(p.stdout[-3500:])
        raise RuntimeError(args)
    return p.stdout

def overlay(name):
    dest = work/name
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name in ('.git','target','loop'): continue
        link = dest/p.name
        if link.is_symlink(): link.unlink()
        link.symlink_to(p)
    if (dest/'loop').exists(): shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
    return dest

def capture():
    dest = overlay('capture')
    src = dest/'loop/src/main.rs'
    src.write_text(src.read_text().replace("fn largest_unit_costs<","fn stock_rank<")+
                   '\n'+Path('oracle/capture.rs').read_text())
    cmd = cargo + ['--bin','exact-loop','--','--nocapture','--test-threads=1']
    output = run(cmd,dest,CARGO_TARGET_DIR=str(work/'capture-build'))
    data = re.findall(r'RANK (\[.*\])',output)
    assert data
    return data

def lit(raw):
    return 'b"'+''.join('\\x%02x'%b for b in raw)+'"'

def replay(data):
    result = []
    for j,line in enumerate(data):
        rows,expected = json.loads(line)
        text = b''
        words = []
        for name,*cost in rows:
            raw = name.encode()
            words.extend([len(text)<<32|len(raw),*cost])
            text += raw
        result.append(f"""
pub fn test_lo_cli_rank_{j}() -> bool:
	facets no_gc, fuel
	var rows: FixedArray[u64, 128]=fixed_new()
	var totals: FixedArray[u64, 96]=fixed_new()
	var slots: FixedArray[u32, 32]=fixed_new()
	var dst: FixedArray[u64, 12]=fixed_new()
""")
        for i,x in enumerate(words):
            result.append(f'\trows[{i}]={x}')
        result.append(f'\tlet count=lo_cli_rank(text: {lit(text)}, rows: rows.as_slice().take({len(words)}), checked: true, edit slots: slots.as_mut_slice().take_mut({len(rows)}), edit totals: totals.as_mut_slice().take_mut({3*len(rows)}), edit dst: dst.as_mut_slice())')
        result.append(f'\tif count!={len(expected)}: return false')
        for i,x in enumerate(sum(expected,[])):
            result.append(f'\tif dst[{i}]!={x}: return false')
        result.append('\treturn true')
    return '\n'.join(result)+'\n'

from stage import stage
from replay import parser

def test(folder, source, data):
    from wasm import vectors
    (folder/'replay.lsrk').write_text(source+'\n'+vectors('all'))
    report = json.loads(run([laser,'test','replay.lsrk','--json'], folder))
    assert report['ok'] and not report['entry_errors'] and report['passed'] and len(report['arms'])==3
    entry, = report['entries']
    assert entry['status']=='complete' and len(entry['tests'])==report['passed']
    assert all(t['status']=='passed' for t in entry['tests'])
    return dict(command='laser test replay.lsrk --json', arms=report['arms'],passed=report['passed'])

def build(folder):
    builds = {}
    for name,flags in [('native',['--static-lib','libcli.a','--emit-abi','abi']),
                       ('wasm',['--target=wasm32','-o','cli.wasm'])]:
        cmd = [laser,'build','cli.lsrk','--release','--lean',*flags,'--json']
        b = json.loads(run(cmd,folder))
        assert b['ok'] and b['verification_mode']=='lean4'
        builds[name]=dict(command='laser '+' '.join(cmd[1:]),approved=b['lean_approved'],
                          residual=b['lean_total']-b['lean_approved'])
    return builds

def main(mode):
    vec=Path('oracle/rank.jsonl')
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        source=stage(folder)
        if mode=='fault':
            test(folder,source,vec.read_text().splitlines())
            return
        snapshot=max(Path('../../base/snapshot').glob('[0-9]*'))
        for src in Path('vendor/base').rglob('*.lsrk'):
            assert src.read_bytes()==(snapshot/src.relative_to('vendor/base')).read_bytes()
            print(src.name,'snapshot',snapshot.name)
        pin=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else env['EXACT3_PIN']
        evidence=dict(exact3=pin,laser=env['K_PIN'],host=platform.platform(),
                      rustc=run(['rustc','--version']).strip(),rung1=build(folder))
        if mode=='bench':
            from bench import bench
            return bench(run,folder,tree)
        from generate import generate
        from wasm import execute,vectors
        fixed,measurement,traces,stats=generate(run,overlay,folder)
        for name,content in [('args',fixed),('measurements',measurement),('traces',traces)]:
            path=Path('oracle/'+name+'.json')
            if mode=='record': path.write_text(content+'\n')
            assert path.read_text()==content+'\n',path
        assert all(stats[n]>=1_000_000 for n in ('argv','drift','document','quote'))
        fresh=capture()
        if mode=='record': vec.write_text('\n'.join(fresh)+'\n')
        assert fresh==vec.read_text().splitlines()
        evidence['rung2']=dict(vectors=len(fresh),capture=' '.join(cargo+['--bin','exact-loop','--','--nocapture','--test-threads=1']),**test(folder,source,fresh))
        evidence['rung2'].update(generated=stats,generate='cargo rustc --release --offline --locked -p exact-loop --example generate --message-format=json -- -L $BUILD -lstatic=cli && generate',wasm=execute(folder,source,vectors('all')))
        evidence['rung3']=dict(claimed=False,reason='No dependent at this pin')
        from integrate import suites
        lib=work/'build'
        lib.mkdir(exist_ok=True)
        shutil.copytree(folder/'abi',lib/'abi',dirs_exist_ok=True)
        shutil.copy(folder/'libcli.a',lib)
        evidence['rung3']['suites']=suites(cargo,overlay,lib,mode=='full')
        print(evidence['rung2'])
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__':
    main(sys.argv[1] if len(sys.argv)>1 else 'check')
