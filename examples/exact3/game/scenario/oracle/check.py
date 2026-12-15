"""Rebuild the reference, generate framed little-endian cases and test the K owner."""
import collections, hashlib, json, os, platform, re, struct, subprocess, sys
from pathlib import Path

s, target = (Path(os.environ[x]) for x in ('S','CARGO_TARGET_DIR'))
r = Path(os.environ.get('R',s/'unused'))
def pin():
    if 'KPORT' in os.environ:
        path=Path(os.environ['KPORT'])/'compiler-pin'
        if path.exists(): return path.read_text().strip()
    return os.environ.get('COMPILER_PIN','dc92ac9bdf9c69cb80b57c2959c232341494323a')
laser = os.environ['LASER']
bench = sys.argv[1:] == ['bench']
log = []
ev = dict(exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
          laser=pin(), host=platform.platform(),
          commands=log, rungs={}, passed=False)
def run(*args, cwd=None, reject=False, env=None):
    args = list(map(str,args))
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       text=True, env=env)
    command = ' '.join(args).replace(str(s),'$S').replace(str(r),'$R').replace(str(target),'$TARGET').replace(laser,'$LASER').replace(str(Path.cwd()),'$CRATE')
    log.append(dict(command=command, status=p.returncode))
    if (p.returncode != 0) != reject:
        log[-1]['output'] = p.stdout[-4000:]
        print(p.stdout[-4000:],flush=True)
        raise RuntimeError(command)
    return p.stdout

def rust():
    deps = ['scenario','core','data','render-core','replay','input']
    run('cargo','build','--offline','--locked','--release',*[a for d in deps for a in ('-p','exact-game-'+d)],cwd=r)
    release = target/'release'
    flags = ['--edition=2021','-O','-Coverflow-checks=yes']
    for path in [release/'deps', *sorted(release.glob('build/*/*/out'))]:
        flags.extend(['-L','dependency='+str(path)])
    for d in deps:
        name = 'exact_game_'+d.replace('-','_')
        flags.extend(['--extern',f'{name}={release}/lib{name}.rlib'])
    src = Path('oracle/bench.rs' if bench else 'oracle/vectors.rs').resolve()
    if bench: flags += ['-L',s,'-lstatic=sc']
    run('rustc',*flags,src,'-o',s/'stock',cwd=r)
    if bench:
        result=run('time','-l' if sys.platform=='darwin' else '-v',s/'stock')
        Path('oracle/bench.txt').write_text(result)
        print(result)
        return
    run('rustc',*flags,Path('oracle/cli.rs').resolve(),'-o',s/'stock-cli',cwd=r)
    raw=run(s/'stock')
    from workspace import harvest
    raw+=harvest(s,r,run,ev)
    Path('oracle/vectors.txt').write_text(raw)
    ev['vectors_sha256']=hashlib.sha256(raw.encode()).hexdigest()
    groups=collections.defaultdict(list)
    for line in raw.splitlines():
        kind, data=line.split()
        groups[kind].append(bytes.fromhex(data))
    ev['vectors']={k:len(rows) for k,rows in groups.items()}
    print(ev['vectors'],flush=True)
    tests={}
    for kind,rows in groups.items():
        tests[kind]=''
        for offset in range(0,len(rows),32):
            batch=rows[offset:offset+32]
            buf=b''.join(struct.pack('<I',len(row))+row for row in batch)
            literal=''.join(f'\\x{b:02x}' for b in buf)
            tests[kind]+=f'''
@export_abi
pub fn test_sc_{kind}_{offset}() -> bool:
	let buf=b"{literal}"
	var at: u32=0
	for j in 0..<{len(batch)}:
		let n=buf.read_u32_le(at)
		let tail=buf.tail(at+4)
		if not sc_check_{kind}(tail.take(n)): return false
		at+=4+n
	return at==buf.len
'''
    return tests

def main():
    # Resolve native-only imports in the fixed join. Original files stay byte-identical.
    body='\n'.join(re.sub(r'^from "fields.lsrk" import .*$', '', Path(x).read_text(),flags=re.M)
                   for x in Path('modules').read_text().split())
    from audit import audit,float_literals
    ev['source_audit']=audit(body)
    float_literals('\n'.join(Path(x).read_text() for x in Path('modules').read_text().split() if not x.startswith('vendor/')))
    src=s/'sc.lsrk'
    src.write_text(body)
    ev['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
    verified={}
    for arch in ['native64','wasm32']:
        stats=json.loads(run(laser,'verify',src,'--lean','--target='+arch,'--json'))
        n=stats['lean_approved_sites']
        verified[arch]=dict(approved=n,residual=stats['lean_total_sites']-n)
    ev['rungs'][1]=verified
    print(verified,flush=True)
    run(laser,'build',src,'--lean','--release','--emit-abi',s/'abi' )
    run('clang','-std=c11','-O3','-ffp-contract=off','-c',s/'abi/sc.c','-o',s/'sc.o')
    run('ar','rcs',s/'libsc.a',s/'sc.o')
    if sys.argv[1:]==['build']:
        run(laser,'build',src,'--target=wasm32','--lean','--release','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'sc.wasm')
        return
    tests=rust()
    if bench: return
    replay='\n'.join(x.read_text() for x in sorted(Path('oracle').glob('*.lsrk')))
    tests['protocol']=''
    suite=s/'suite.lsrk'
    suite.write_text(body+replay+''.join(tests.values()))
    ev['suite_audit']=audit(suite.read_text())
    result=run(laser,'test',suite)
    print(result[-400:],flush=True)
    run(laser,'build',suite,'--target=wasm32','--lean','--release','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'suite.wasm')
    wasm=run('node','oracle/wasm.mjs',s/'suite.wasm')
    count=suite.read_text().count('pub fn test_sc_')
    assert int(wasm.split()[0])==count
    from adapter.overlay import integrated
    integrated(s,r,run,ev)
    ev['rungs'][3]=ev.pop('integration')
    from mutants import select
    killed=[]
    controls=set()
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        group,old,new=line.split('\t')
        assert body.count(old)==1,old
        mutant=s/'mutant.lsrk'
        unit=select(body+replay+tests[group],group)
        assert unit.count(old)==1,old
        if group not in controls:
            mutant.write_text(unit)
            run(laser,'test',mutant)
            controls.add(group)
        mutant.write_text(unit.replace(old,new))
        result=run(laser,'test',mutant,reject=True)
        if 'test_sc_'+group not in result: raise RuntimeError(result[-1000:])
        if not re.search('FAIL test_sc_'+group+'_',result): raise RuntimeError(result[-1000:])
        killed.append(line)
        print('refused',len(killed),group,flush=True)
    ev['rungs'][2]=dict(vectors=sum(ev['vectors'].values()),mutations=killed,
                        controls=len(controls),tests_per_arm=count,wasm=wasm.strip())
    print(wasm.strip(),len(killed),'mutations refused',flush=True)
    assert pin()==ev['laser']
    ev['passed']=True
try:
    main()
finally:
    if not sys.argv[1:]: Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
