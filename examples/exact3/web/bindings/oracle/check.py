import hashlib,json,os,platform,shlex,shutil,subprocess,sys
from pathlib import Path
from stage import work

env=os.environ
mode=sys.argv[1]
laser=env['LASER']
evidence=dict(compiler_pin=env['K_PIN'],host=platform.platform(),failures=[])
stage=evidence['rung1']=dict(commands=[])

def clean(s):
    for name in ('TMPDIR','RUST_TREE','LASER','CARGO_TARGET_DIR','HOME'):
        if env.get(name): s=s.replace(env[name],'$'+name)
    return s

def run(*args,**kw):
    label=clean(shlex.join(list(map(str,args))))
    stage['commands'].append(label)
    print(label,flush=True)
    p=subprocess.run(args,capture_output=True,text=True,**kw)
    if p.returncode:
        raise RuntimeError(label+'\n'+p.stdout[-2000:]+p.stderr[-3000:])
    return p.stdout

def literal(text):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in text.encode())+'"'

def tests(rows):
    cases=[Path('oracle/replay.lsrk').read_text()]
    from replay import query_cases
    cases.append(query_cases())
    for i,(op,flags,src,result) in enumerate(rows):
        expected=literal(next(iter(result.values())))
        code=5 if 'Err' in result else 0
        cases.append(f'pub fn test_web_bindings_{i}() -> bool:\n\tfacets fuel\n\treturn web_bindings_compare(op: {op}, flags: {flags}, source: {literal(src)}, expected: {expected}, code: {code})\n')
    return '\n'.join(cases)

def build():
    src=work/'webbindings.lsrk'
    body='\n'.join(p.read_text() for p in map(Path,Path('order').read_text().splitlines()))
    src.write_text(body)
    for p in Path('vendor').rglob('*.lsrk'):
        shutil.copyfile(p,work/p.name)
    stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    for target in ['native64','wasm32']:
        r=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert r['ok'] and r['lean_certify_ok'] and r['verification_mode']=='lean4'
        a=r['lean_approved_sites']
        stage[target]=dict(approved=a,residual=r['lean_total_sites']-a)
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libwebbindings.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'webbindings.wasm')
    return body

def replay(body,rows,mutation=False):
    test=work/'replay.lsrk'
    suite=tests(rows)
    test.write_text(body+'\n'+suite)
    cmd=[laser,'test',test,'--json','--pilot-fuel','200000000']
    if mutation:
        p=subprocess.run(cmd,capture_output=True,text=True)
        assert p.returncode and json.loads(p.stdout)['passed']<suite.count('pub fn test_'),p.stdout[-500:]+p.stderr[-500:]
        return
    result=json.loads(run(*cmd))
    assert result['ok'] and result['passed']==suite.count('pub fn test_') and result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'],arms=result['arms'],vectors=len(rows))
    print(stage['passed'],stage['arms'],flush=True)

def main():
    global stage
    body=build()
    if mode=='build': return
    evidence.update(rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    if mode=="bench":
        from measure import measure
        return measure(run,evidence)
    stage=evidence['rung2']=dict(commands=[])
    from stage import prepare,tree,rust
    prepare()
    out=work/'answers.json'
    out.unlink(missing_ok=True)
    print(run('cargo','test','--manifest-path',tree/'Cargo.toml','--offline','--locked','-p','exact-static-web','--lib','harvest_web_bindings',
              env=dict(env,WEB_VECTORS=str(out),WEB_QUERIES=str(work/'queries.json'),CARGO_TARGET_DIR=str(work/'test'))))
    query=Path('oracle/queries.json')
    raw=(work/'queries.json').read_bytes()
    if mode=='harvest': query.write_bytes(raw)
    assert raw==query.read_bytes()
    stage['queries']=len(json.loads(raw))
    rows=json.loads(out.read_bytes())
    vector=Path('oracle/vectors.json')
    if mode=='harvest': vector.write_bytes(out.read_bytes())
    assert rows and rows==json.loads(vector.read_bytes())
    replay(body,rows)
    stage['wasm_calls']=int(run('node','oracle/wasm.mjs',work/'webbindings.wasm'))
    stage['mutation_check']='node oracle/wasm.mjs $TMPDIR/mutated.wasm'
    stage['mutations']=[]
    for old,new in [('cacheRefuse();','cacheAccept();'),('first==buf.len','first!=buf.len'),('buf.len>dst.len','buf.len>=dst.len'),
        ('viewportForget(id)','viewportForget(k)'),('version(site,key,true)','version(site,key,false)'),
        ('routeSeen.locals.add','routeSeen.locals.has'),('scopeRetire(acceptedScope','scopeRetire(routeSeen'),
        ('scopeKeep(identity,old.scope)','scopeKeep(key,old.scope)'),('cacheUndo=[]','cacheUndo=null'),
        ('let cacheUndo;','let cacheUndo=[];'),('node.removeAttribute(name)','node.removeAttribute(value)'),
        ('members(site,key):[]','members(key,site):[]'),('function kept(id','function kept(key'),
        ('const bindingCache=cacheTrack','let bindingCache=cacheTrack'),
        ('count==32: return false','count==31: return false'),('id==62: return true','id==63: return true'),
        ('op!=27 and op!=40','op!=27 and op!=39'),('last.op!=40','last.op!=41'),
        ('id==133 and depends','id==132 and depends'),('id<14 or id==22','id<13 or id==22'),
        ('id==37 or id==38','id==37 or id==39'),('ids[i]==id','ids[i]!=id'),
        ('nodes[i*4+3]==1','nodes[i*4+3]==2'),('n==16: return 17','n==15: return 17')]:
        assert old in body
        mutated=body.replace(old,new,1)
        source=work/'mutated.lsrk'
        source.write_text(mutated)
        wasm=work/'mutated.wasm'
        run(laser,'build',source,'--release','--lean','--target=wasm32','-o',wasm)
        result=subprocess.run(['node','oracle/wasm.mjs',wasm],capture_output=True,text=True)
        assert result.returncode and 'AssertionError' in result.stderr,(old,result.stderr[-500:])
        stage['mutations'].append([old,new])
    stage=evidence['rung3']=dict(commands=[],complete=False)

if __name__=='__main__':
    try: main()
    except Exception as exc:
        evidence['failures'].append(clean(str(exc) or repr(exc)))
        raise
    finally:
        if mode in ('harvest','check'):
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
