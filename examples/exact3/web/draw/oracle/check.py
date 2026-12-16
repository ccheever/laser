import os, platform, sys, re, json, shlex, subprocess, shutil, hashlib
from pathlib import Path as P

env = os.environ
work = P(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
evidence = dict(host=platform.platform(), compiler_pin=env['K_PIN'], failures=[])
stage = evidence['rung1'] = dict(commands=[])

def clean(s):
    s=s.replace(str(P.cwd()),'.')
    for k in ['TMPDIR','LASER','CARGO_TARGET_DIR','RUST_TREE','HOME']:
        if env.get(k):
            s = s.replace(env[k],'$'+k).replace(str(P(env[k]).resolve()),'$'+k)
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
    run('rustc','--edition=2021','-O','oracle/unicode.rs','-o',work/'unicode')
    table,count=run(work/'unicode').splitlines()
    assert table in P('layout.lsrk').read_text().splitlines(), 'Rust debug escapes changed'
    stage['unicode_scalars']=int(count)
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

def tests(only=None,rows=None):
    lines=[]
    if rows is None: rows=P('oracle/vectors.tsv').read_text().splitlines()
    for i,line in enumerate(rows):
        kind,m,a,b,code,answer,*meta=line.split('\t')
        if only and kind not in only.split(','): continue
        if kind=='path':
            lines.append(f'''pub fn test_web_draw_path_{i}() -> bool:
	return web_draw_path(app: {literal(a)},file: {literal(b)})=={code}
''')
            continue
        if kind in ('emit','runtime','children','request'):
            call={'emit':f'web_drawing_emit(s: {literal(a)},transport: {m},',
                  'request':f'web_draw_request(name: {literal(a)},detail: {literal(b)},step: {m},flags: {code},pages: {meta[0] if meta else 1},',
                  'runtime':f'web_draw_runtime(url: {literal(a)},',
                  'children':f'web_draw_children(site: {m},index: {code},args: {literal(a)},children: {literal(b)},'}[kind]
            lines.append(f'''pub fn test_web_draw_{kind}_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,len(answer)//2)}]=fixed_new()
	let n={call}edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and dst.as_slice().eq_at(0,{literal(answer)})
''')
            continue
        if kind=='manifest':
            n=len(answer)//2
            if m=='0':
                call=f'web_draw_manifest_names(manifest: {literal(a)},edit info: info.as_mut_slice(),edit dst: dst.as_mut_slice())'
                check=f'info[0]=={code}'
            else:
                f,lo,hi=code.split(',')
                call=f'web_draw_manifest_row(manifest: {literal(a)},name: {literal(b)},edit info: info.as_mut_slice(),edit dst: dst.as_mut_slice())'
                check=f'info[0]=={f} and info[1]=={lo} and info[2]=={hi}'
            lines.append(f'''pub fn test_web_draw_manifest_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	var info: FixedArray[u32,3]=fixed_new()
	let n={call}
	return n=={n} and {check} and dst.as_slice().eq_at(0,{literal(answer)})
''')
            continue
        if kind in ('input','assets'):
            n=len(answer)//2
            call=(f'web_draw_publish_input(inputs: {literal(a)},key: {literal(b)},content: {literal(meta[0])},' if kind=='input'
                  else f'web_drawing_publish(s: {literal(a)},transport: {m},assets: {literal(b)},')
            lines.append(f'''pub fn test_web_draw_{kind}_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	let n={call}edit dst: dst.as_mut_slice())
	return n=={n} and dst.as_slice().eq_at(0,{literal(answer)})
''')
            continue
        if kind=='module':
            lines.append(f'''pub fn test_web_draw_module_{i}() -> bool:
	let s={literal(a)}
	let layout={literal(b)}
	let full={literal(answer)}
	var dst: FixedArray[u8,{max(1,len(answer)//2)}]=fixed_new()
	var info: FixedArray[u32,2]=fixed_new()
	let n=web_draw_module(s:,layout:,pages: {m},edit info: info.as_mut_slice(),edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and info[0]=={code} and info[1]=={meta[0]} and dst.as_slice().eq_at(0,full) and web_draw_cap_module(s:,layout:,pages: {m},status: {code},full:)
''')
            continue
        if kind=='pack':
            lines.append(f'''pub fn test_web_draw_pack_{i}() -> bool:
	let full={literal(answer)}
	var dst: FixedArray[u8,{max(1,len(answer)//2)}]=fixed_new()
	let n=web_draw_pack(mask: {m},edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and dst.as_slice().eq_at(0,full) and web_draw_cap_pack(mask: {m},full:)
''')
            continue
        if kind=='diff':
            lines.append(f'''pub fn test_web_draw_diff_{i}() -> bool:
	let s={literal(a)}
	let other={literal(b)}
	let full={literal(answer)}
	var dst: FixedArray[u8,{max(1,len(answer)//2)}]=fixed_new()
	let n=web_draw_selected(s:,other:,mode: {m},id: {code},edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and dst.as_slice().eq_at(0,full) and web_draw_cap_diff(s:,other:,mode: {m},id: {code},full:)
''')
            continue
        if kind=='layout':
            size,mask=meta
            check='' if code=='5' else f' and info[1]=={size} and info[2]=={mask}'
            lines.append(f'''pub fn test_web_draw_layout_{i}() -> bool:
	var dst: FixedArray[u8,{len(answer)//2}]=fixed_new()
	var info: FixedArray[u32,3]=fixed_new()
	let s={literal(a)}
	let full={literal(answer)}
	let n=web_layout_from_contract(s:,op: {m},mask: {b},edit info: info.as_mut_slice(),edit dst: dst.as_mut_slice())
	return n=={len(answer)//2} and info[0]=={code}{check} and dst.as_slice().eq_at(0,full) and web_draw_cap_layout(s:,op: {m},mask: {b},code: {code},full:)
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

def replay(src, reject=False,only=None,rows=None):
    path=work/'replay.lsrk'
    body=tests(only,rows)
    path.write_text(src+'\n'+body)
    res=json.loads(run(laser,'test',path,'--pilot-fuel','200000000','--json',reject=reject))
    if reject:
        assert res['failed']>0
    else:
        assert res['ok'] and res['passed']==body.count('pub fn test_') and res['passed']
        assert res['arms']==['native-o3','native-asan-ubsan','pilot']
        stage.update(passed=res['passed'],arms=res['arms'])
        print(res,flush=True)

def cases(src):
    global stage
    from capture import collect
    parent=stage
    stage=parent['cases']=dict(commands=[])
    rows=collect(work,stage,run)
    stage['rust_passed']=stage.pop('passed')
    replay(src,rows=rows)
    stage['wasm']=json.loads(run('node','oracle/wasm.mjs',work/'webdraw.wasm',work/'test-cases.tsv'))
    stage=parent

def main():
    global stage
    if mode not in ('check','k','bench','seeds','audit','replay','harvest','vectors','cases','focused','linked'):
        raise ValueError(mode)
    if mode=='audit':
        from audit import sweep
        sweep(work)
        return
    if mode=='harvest':
        rust()
        return
    base=P(env.get('DRAW_BASE','../../base/snapshot')).resolve()
    latest=max(p for p in base.iterdir() if p.name.isdigit())
    stage['base']={}
    for f in sorted(P('vendor/base/006').glob('*.lsrk')):
        assert (latest/f.name).read_bytes()==f.read_bytes(), 'base copy differs: '+str(f)
        stage['base'][f.name]=latest.name
        print(f.name,'matches snapshot',latest.name,flush=True)
        shutil.copy(f,work/f.name)
    shutil.copy(P(env.get('DRAW_TYPES','../types.lsrk')),work/'types.lsrk')
    shutil.copy(P(env.get('DRAW_SHARED','../shared'))/'file_map.lsrk',work/'file_map.lsrk')
    src='\n'.join(P(f).read_text() for f in P('order').read_text().splitlines())
    imports=re.findall('^from .*',src,re.M)
    src='\n'.join(imports)+'\n'+re.sub('^from .*\n','',src,flags=re.M)
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M)
    assert len(set(names))==len(names), 'duplicate names in K join'
    stage['declarations']=len(names)
    file=work/'webdraw.lsrk'
    file.write_text(src)
    if mode=='replay':
        replay(src,only=env.get('DRAW_SUBSET'))
        return
    stage.update(sha256=hashlib.sha256(src.encode()).hexdigest())
    if mode=='seeds':
        seeds(src)
        P(env.get('DRAW_SEED_RESULT','seed-results.json')).write_text(json.dumps(stage,indent=2)+'\n')
        return
    for target,flags in [('native',['--emit-abi',work,'--static-lib',work/'libwebdraw.a']),
                         ('wasm32',['--target=wasm32','-o',work/'webdraw.wasm'])]:
        log=run(laser,'build',file,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=a,residual=t-a)
    from integrate import binding_digest
    stage['binding_sha256']=binding_digest((work/'webdraw.rs').read_bytes())
    stage=evidence['rung2']=dict(commands=[])
    if mode in ('linked','focused'):
        from integrate import integrate, verify_trace
        stage=evidence['rung3']=dict(commands=[])
        evidence.update(rustc=run('rustc','--version').strip(),rust_pin=env['EXACT3_PIN'])
        complete=integrate(work,stage,run,clean,focused_only=mode=='focused')
        verify_trace(stage)
        if not complete: raise RuntimeError('Integrated suite failed. See rung3 results and oracle/failures.')
        return
    if mode=='cases':
        evidence.update(rustc=run('rustc','--version').strip(),rust_pin=env['EXACT3_PIN'])
        cases(src)
        return
    if mode!='k': rust()
    if mode in ('bench','check'):
        from bench import benchmark
        benchmark(work,run)
        stage['benchmark']='bench.json'
        if mode=='bench': return
    replay(src)
    if mode=='k': return
    stage['wasm']=json.loads(run('node','oracle/wasm.mjs',work/'webdraw.wasm'))
    run('rustc','--edition=2021','-O','oracle/compare.rs','-L',work,'-lstatic=webdraw','-o',work/'compare')
    ok,err=map(int,run(work/'compare').split())
    assert ok and err and ok+err>=1000000
    stage['turn_generated']=dict(success=ok,refused=err)
    run('rustc','--edition=2021','-O','oracle/bulk.rs','@'+str(work/'flags'),'-L',work,
        '-lstatic=webdraw','-o',work/'bulk')
    bulk=json.loads(run(work/'bulk'))
    assert len(bulk)==4 and all(ok and err and ok+err>=1000000 for err,ok in bulk)
    for name,(err,ok) in zip(['layout','signature','module','selection'],bulk):
        stage[name+'_generated']=dict(success=ok,refused=err)
    grammar=stage['module_grammar']=json.loads(run(work/'bulk','modules'))
    print({k:v for k,v in grammar.items() if k!='first_difference'},flush=True)
    assert grammar['compared']==1000000 and grammar['accepted'] and grammar['identical_refusals'], grammar
    if grammar['different']:
        raise RuntimeError('Generated drawer modules differ: '+json.dumps(grammar['first_difference'])[:3000])
    seams=stage['seam_generated']=json.loads(run(work/'bulk','manifests'))
    print(seams,flush=True)
    assert seams['manifests']==1000000 and seams['inserts']==1000000 and seams['publications']==1000000, seams
    if seams['manifest_differences'] or seams['insert_differences'] or seams['publication_differences']:
        raise RuntimeError('Generated manifest or publication results differ: '+str(seams['first_difference'])[:3000])
    if mode=='vectors':
        return
    edited=stage['edited_signatures']=json.loads(run(work/'bulk','edited'))
    print(edited,flush=True)
    assert edited['inputs']==1000000
    assert edited['accepted']+edited['identical_refusals']+edited['different_refusals']+edited['different_decisions']==edited['inputs']
    assert edited['different_decisions']==0
    if edited['different_refusals']:
        evidence['failures'].append(f"Malformed signatures with different refusal text: {edited['different_refusals']} / {edited['inputs']}")
    # Use dedicated scratch trees for each mutation process. The Rust
    # suite keeps its two Cargo jobs. Each mutation worker drives one K test.
    from concurrent.futures import ThreadPoolExecutor
    from integrate import integrate, verify_trace
    from audit import audit, report, groups
    assert set(P('order').read_text().splitlines())=={f+'.lsrk' for f in groups}
    checks=stage
    with ThreadPoolExecutor(max_workers=2) as pool:
        seeded=pool.submit(seed_worker)
        mutants=[pool.submit(audit,work,f) for f in groups]
        try:
            cases(src)
            stage=evidence['rung3']=dict(commands=[])
            complete=integrate(work,stage,run,clean)
            verify_trace(stage)
        finally:
            checks['seed_run']=seeded.result()
            for result in mutants:
                result.result()
            checks['sweep']=report(work)
            if checks['sweep']['refused']!=checks['sweep']['seeded']:
                raise RuntimeError(str(checks['sweep']))
    if not complete: raise RuntimeError('Integrated suite failed. See rung3 results and oracle/failures.')

    if edited['different_refusals']: raise RuntimeError('Malformed signature diagnostics differ')

def seed_worker():
    path=work/'seed-results.json'
    subprocess.run(['./check.sh','seeds'],check=True,env=dict(env,DRAW_SEED_RESULT=str(path)))
    return json.loads(path.read_text())

def seeds(src):
    stage['mutations']=[]
    for good,bad in [('if mode==2:\n\t\trc=', 'if mode==1:\n\t\trc='),('if at<0:', 'if at<=0:'),
                     ('if b==45: b=95','if b==44: b=95'),('var offset: u32=24','var offset: u32=25'),
                     ('if (mask&10)!=0:', 'if (mask&2)!=0:'),('if open==1:','if open==2:'),
                     ('if not web_draw_put(edit buf:,s: b"string "): return false','if web_draw_put(edit buf:,s: b"string "): return false'),
                     ('if expected!=as_u64(id):','if expected==as_u64(id):'),
                     ('if base<abi.data_end:', 'if base>abi.data_end:'),
                     ('if available<needed:', 'if available<=needed:'),
                     ('value=x*%y','value=x+%y'),
                     ('value=x+%y','value=x+y'),
                     ('if flags!=1 and end>abi.data_end:', 'if flags==0 and end>abi.data_end:'),
                     ('if value<8589934592 or base<8', 'if base<8'),
                     ('base%8!=0', 'base%4!=0'),
                     ('web_draw_byte(s:,edit c:)!=1: return false','web_draw_byte(s:,edit c:)>1: return false'),
                     ('if step==1 and (flags&1)==0:', 'if step==1:'),
                     ('if rgba==1: pixels=true','if rgba==0: pixels=true'),
                     ('if text[i]==60:', 'if text[i]==61:'),
                     ('if ordinal==n and scale:', 'if ordinal!=n and scale:'),
                     ('pages<=65536: return 0','pages<65536: return 0'),
                     ('if order==0: first=prev.args','if order!=0: first=prev.args'),
                     ('c.epoch!=epoch','c.epoch==epoch'),
                     ('return k.len==name.len+4 and','return k.len==name.len+3 and'),
                     ('if not web_draw_text(key): return -2','if web_draw_text(key): return -2')]:
        assert src.count(good)==1, good
        groups={'turn':'turn','module':'module','wasm':'module','writers':'pack',
                'signature':'diff','difference':'diff','layout':'layout','form':'layout',
                'assets':'runtime','carrier':'emit','projection':'children','selection':'diff','effects':'children',
                'manifest':'manifest','publish':'input'}
        kind=next(v for f,v in groups.items() if good in P(f+'.lsrk').read_text())
        replay(src.replace(good,bad),True,kind)
        stage['mutations'].append(dict(group=kind,original=good,mutated=bad))

try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    if mode in ('cases','focused','linked'):
        P(mode+'-results.json').write_text(json.dumps(evidence,indent=2)+'\n')
    if mode in ('check','vectors'):
        P('evidence.json' if mode=='check' else 'vectors-results.json').write_text(json.dumps(evidence,indent=2)+'\n')
