import os, platform, sys, re, json, shlex, subprocess, shutil, hashlib
from pathlib import Path as P

env = os.environ
work = P(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
evidence = dict(host=platform.platform(), compiler_pin=env['K_PIN'], failures=[])
stage = evidence['rung1'] = dict(commands=[])

def clean(s):
    for k in ['TMPDIR','LASER','CARGO_TARGET_DIR','RUST_TREE','HOME']:
        if env.get(k):
            s = s.replace(env[k],'$'+k)
    return s

def run(*cmd, reject=False, **kw):
    label=clean(shlex.join(list(map(str,cmd))))
    print(label[:170],flush=True)
    stage['commands'].append(label)
    p=subprocess.run(cmd,capture_output=True,text=True,**kw)
    if bool(p.returncode)!=reject:
        raise RuntimeError(label+'\n'+p.stdout[-2500:]+p.stderr[-3000:])
    return p.stdout

def fragment(src, first, last):
    text=(P(env['RUST_TREE'])/'web/src'/src).read_text()
    start=text.index(first)
    return text[start:text.index(last,start)]

def rust():
    evidence.update(rustc=run('rustc','--version').strip(),rust_pin=env['EXACT3_PIN'])
    tree=P(env['RUST_TREE'])
    assert evidence['rustc'].split()[1] in (tree/'rust-toolchain.toml').read_text()
    (work/'turn.rs').write_text(fragment('drawing.rs','const TURN_HOOKS','#[test]'))
    (work/'replace.rs').write_text(fragment('events.rs','pub(crate) fn replace_once','/// The runner'))
    log=run('cargo','build','--offline','--locked','-p','exact-static-web','--message-format=json',cwd=tree)
    libs={}
    dirs=set()
    for line in log.splitlines():
        row=json.loads(line)
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                libs[row['target']['name']]=f
                dirs.add(str(P(f).parent))
    args=[a for d in sorted(dirs) for a in ('-L',d)]
    for name in ['exact_static_web']:
        args.extend(['--extern',name+'='+libs[name]])
    (work/'flags').write_text('\n'.join(args)+'\n')
    run('rustc','--edition=2021','-O','oracle/harvest.rs','@'+str(work/'flags'),'-o',work/'oracle')
    data=run(work/'oracle')
    if mode=='harvest': P('oracle/vectors.tsv').write_text(data)
    assert data==P('oracle/vectors.tsv').read_text(), 'Rust vectors differ'
    stage['oracle_rows']=len(data.splitlines())

def literal(h):
    return 'b"'+''.join(chr(v) if 32<=v<127 and v not in (34,92) else f'\\x{v:02x}' for v in bytes.fromhex(h))+'"'

def tests():
    lines=[]
    for i,line in enumerate(P('oracle/vectors.tsv').read_text().splitlines()):
        kind,m,a,b,code,answer=line.split('\t')
        n=len(answer)//2
        lines.append(f'''pub fn test_web_draw_{kind}_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	var status: FixedArray[u32,1]=fixed_new()
	let n=web_draw_turn(source: {literal(a)}, script: {literal(b)}, mode: {m}, edit status: status.as_mut_slice(), edit dst: dst.as_mut_slice())
	return n=={n} and status[0]=={code} and dst.as_slice().eq_at(0,{literal(answer)})
''')
    return '\n'.join(lines)+P('oracle/tests.lsrk').read_text()

def replay(src, reject=False):
    path=work/'replay.lsrk'
    body=tests()
    path.write_text(src+'\n'+body)
    res=json.loads(run(laser,'test',path,'--pilot-fuel','200000000','--json',reject=reject))
    if reject:
        assert res['failed']>0
    else:
        assert res['ok'] and res['passed']==body.count('pub fn test_') and res['passed']
        assert res['arms']==['native-o3','native-asan-ubsan','pilot']
        stage.update(passed=res['passed'],arms=res['arms'])
        print(res,flush=True)

def main():
    global stage
    if mode=='harvest':
        rust()
        return
    for f in P('vendor/base/006').glob('*.lsrk'):
        shutil.copy(f,work/f.name)
    shutil.copy(P(env.get('DRAW_TYPES','../types.lsrk')),work/'types.lsrk')
    src='\n'.join(P(f+'.lsrk').read_text() for f in ['bytes','turn'])
    file=work/'webdraw.lsrk'
    file.write_text(src)
    if mode=='replay':
        replay(src)
        return
    stage.update(sha256=hashlib.sha256(src.encode()).hexdigest())
    for target,flags in [('native',['--emit-abi',work,'--static-lib',work/'libwebdraw.a']),
                         ('wasm32',['--target=wasm32','-o',work/'webdraw.wasm'])]:
        log=run(laser,'build',file,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=a,residual=t-a)
    stage=evidence['rung2']=dict(commands=[])
    if mode!='k': rust()
    if mode=='bench':
        from bench import benchmark
        benchmark(work,run)
        return
    replay(src)
    if mode=='k': return
    stage['wasm']=json.loads(run('node','oracle/wasm.mjs',work/'webdraw.wasm'))
    run('rustc','--edition=2021','-O','oracle/compare.rs','-L',work,'-lstatic=webdraw','-o',work/'compare')
    ok,err=map(int,run(work/'compare').split())
    assert ok and err and ok+err>=1000000
    stage['turn_generated']=dict(success=ok,refused=err)
    stage['mutations']=[]
    for good,bad in [('mode==2:', 'mode==1:'),('if at<0:', 'if at<=0:')]:
        assert src.count(good)==1
        replay(src.replace(good,bad),True)
        stage['mutations'].append(good)

try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    if mode=='check':
        P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
