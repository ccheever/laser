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
    from carrier import private_methods
    private_methods(work,tree,fragment)
    layout=(tree/'web/src/drawing_layout.rs').read_text().replace('//!','//',1)
    (work/'drawing_layout.rs').write_text(layout+P('oracle/layout_cases.rs').read_text())
    shutil.copy(tree/'web/src/drawing-pack.js',work)
    (work/'drawing_module.rs').write_text((tree/'web/src/drawing_module.rs').read_text().replace('//!','//',1))
    (work/'pixels.rs').write_text(fragment('../tests/commit-window-drawing.rs','const PIXELS','#[test]'))
    log=run('cargo','test','--no-run','--test','commit-window-drawing','--offline','--locked','-p','exact-static-web','--message-format=json',cwd=tree)
    libs={}
    dirs=set()
    for line in log.splitlines():
        row=json.loads(line)
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                libs[row['target']['name']]=f
                dirs.add(str(P(f).parent))
    args=[a for d in sorted(dirs) for a in ('-L',d)]
    for name in ['exact_static_web','exact_plan','contract','contract_lower','serde','serde_json','sha2','wasmparser','wat','exact_data_seam']:
        args.extend(['--extern',name+'='+libs[name]])
    (work/'flags').write_text('\n'.join(args)+'\n')
    run('rustc','--edition=2021','-O','oracle/harvest.rs','@'+str(work/'flags'),'-o',work/'oracle')
    data=run(work/'oracle')
    if mode=='harvest': P('oracle/vectors.tsv').write_text(data)
    assert data==P('oracle/vectors.tsv').read_text(), 'Rust vectors differ'
    stage['oracle_rows']=len(data.splitlines())

def literal(h):
    return 'b"'+''.join(chr(v) if 32<=v<127 and v not in (34,92) else f'\\x{v:02x}' for v in bytes.fromhex(h))+'"'

def tests(only=None):
    lines=[]
    for i,line in enumerate(P('oracle/vectors.tsv').read_text().splitlines()):
        kind,m,a,b,code,answer,*meta=line.split('\t')
        if only and kind!=only: continue
        if kind in ('emit','runtime','children'):
            call={'emit':f'web_drawing_emit(s: {literal(a)},transport: {m},',
                  'runtime':f'web_draw_runtime(url: {literal(a)},',
                  'children':f'web_draw_children(site: {m},index: {code},args: {literal(a)},children: {literal(b)},'}[kind]
            lines.append(f'''pub fn test_web_draw_{kind}_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,len(answer)//2)}]=fixed_new()
	let n={call}edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and dst.as_slice().eq_at(0,{literal(answer)})
''')
            continue
        if kind=='module':
            lines.append(f'''pub fn test_web_draw_module_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,len(answer)//2)}]=fixed_new()
	var info: FixedArray[u32,2]=fixed_new()
	let n=web_draw_module(s: {literal(a)},layout: {literal(b)},pages: {m},edit info: info.as_mut_slice(),edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and info[0]=={code} and info[1]=={meta[0]} and dst.as_slice().eq_at(0,{literal(answer)})
''')
            continue
        if kind in ('diff','pack'):
            call=f'web_draw_pack(mask: {m},' if kind=='pack' else f'web_draw_selected(s: {literal(a)},other: {literal(b)},mode: {m},id: {code},'
            lines.append(f'''pub fn test_web_draw_{kind}_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,len(answer)//2)}]=fixed_new()
	let n={call}edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and dst.as_slice().eq_at(0,{literal(answer)})
''')
            continue
        if kind=='layout':
            size,mask=meta
            check='' if code=='5' else f' and info[1]=={size} and info[2]=={mask}'
            lines.append(f'''pub fn test_web_draw_layout_{i}() -> bool:
	var dst: FixedArray[u8,{len(answer)//2}]=fixed_new()
	var info: FixedArray[u32,3]=fixed_new()
	let n=web_layout_from_contract(s: {literal(a)},op: {m},mask: {b},edit info: info.as_mut_slice(),edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and info[0]=={code}{check} and dst.as_slice().eq_at(0,{literal(answer)})
''')
            continue
        n=len(answer)//2
        lines.append(f'''pub fn test_web_draw_{kind}_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	var status: FixedArray[u32,1]=fixed_new()
	let n=web_draw_turn(source: {literal(a)}, script: {literal(b)}, mode: {m}, edit status: status.as_mut_slice(), edit dst: dst.as_mut_slice())
	return n=={n} and status[0]=={code} and dst.as_slice().eq_at(0,{literal(answer)})
''')
    return '\n'.join(lines)+P('oracle/tests.lsrk').read_text()

def replay(src, reject=False,only=None):
    path=work/'replay.lsrk'
    body=tests(only)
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
    src='\n'.join(P(f+'.lsrk').read_text() for f in ['bytes','turn','form','layout','writers','signature','difference','wasm','module','assets','carrier','projection','selection'])
    imports=re.findall('^from .*',src,re.M)
    src='\n'.join(imports)+'\n'+re.sub('^from .*\n','',src,flags=re.M)
    file=work/'webdraw.lsrk'
    file.write_text(src)
    if mode=='replay':
        replay(src,only=env.get('DRAW_SUBSET'))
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
    for good,bad in [('if mode==2:\n\t\trc=', 'if mode==1:\n\t\trc='),('if at<0:', 'if at<=0:'),
                     ('if b==45: b=95','if b==44: b=95'),('var offset: u32=24','var offset: u32=25'),
                     ('if (mask&10)!=0:', 'if (mask&2)!=0:'),('let tuple=open==1','let tuple=open==2'),
                     ('if expected!=as_u64(id):','if expected==as_u64(id):'),
                     ('if base<abi.data_end:', 'if base>abi.data_end:'),
                     ('if available<needed:', 'if available<=needed:'),
                     ('value=x*%y','value=x+%y')]:
        assert src.count(good)==1
        kind=('turn' if good in P('turn.lsrk').read_text() else 'module' if good in P('module.lsrk').read_text() or good in P('wasm.lsrk').read_text() else 'pack' if good in P('writers.lsrk').read_text() else 'diff' if good in P('signature.lsrk').read_text() or good in P('difference.lsrk').read_text() else 'layout')
        replay(src.replace(good,bad),True,kind)
        stage['mutations'].append(good)

try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    if mode=='check':
        P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
