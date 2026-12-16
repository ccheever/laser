import hashlib,json,os,platform,shlex,shutil,subprocess,sys
from pathlib import Path
from stage import work
from outcomes import require_complete
from faults import audit_faults,audit_mutant,with_limits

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
    cases.append(Path('oracle/private.lsrk').read_text())
    cases.append(Path('oracle/boundaries.lsrk').read_text())
    for i,(op,flags,src,result,*args) in enumerate(rows):
        pins,placement=args if op==12 else ("","")
        nodes,slots=args if op==13 else (0,0)
        expected=literal(next(iter(result.values())))
        code=5 if 'Err' in result else 0
        cases.append(f'pub fn test_web_bindings_{i}() -> bool:\n\tfacets fuel\n\treturn web_bindings_compare(op: {op}, flags: {flags}, source: {literal(src)}, expected: {expected}, pins: {literal(pins)}, placement: {literal(placement)}, nodes: {nodes}, slots: {slots}, code: {code})\n')
    return '\n'.join(cases)

def build():
    src=work/'webbindings.lsrk'
    from assembly import assemble
    body=assemble()
    from inventory import audit
    stage['inventory']=audit(body)
    src.write_text(body)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    from assembly import stage_shared
    stage_shared(work)
    shutil.copyfile('vendor/base/007/fields.lsrk',work/'fields.lsrk')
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
    cmd=[laser,'test',test,'--json','--pilot-fuel','200000000','--native-timeout-ms','3600000']
    if mutation:
        p=subprocess.run(cmd,capture_output=True,text=True)
        assert p.returncode==1,p.stdout[-500:]+p.stderr[-500:]
        require_complete(json.loads(p.stdout),test,fault=True)
        return
    result=json.loads(run(*cmd))
    stage['entry']=require_complete(result,test)
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'],arms=result['arms'],vectors=len(rows))
    print(stage['passed'],stage['arms'],flush=True)

def main():
    global stage
    assert mode in ('check','differential','build','bench','style-bench','provider-bench','constant-bench','harvest','combined','limits','frames','replay','proof-bits')
    if mode=='frames':
        from frames import verify
        return verify(run,evidence)
    if mode=='limits':
        from limits import verify
        return verify(run,evidence)
    if mode=='combined':
        import combined
        return
    body=build()
    if mode=='build': return
    if mode=='replay':
        stage=evidence['replay']=dict(commands=[])
        replay(body,json.loads(Path('oracle/vectors.json').read_bytes()))
        stage['sha256']=hashlib.sha256((work/'replay.lsrk').read_bytes()).hexdigest()
        stage['wasm_calls']=int(run('node','oracle/wasm.mjs',work/'webbindings.wasm'))
        Path('replay.json').write_text(json.dumps(evidence,indent=2)+'\n')
        return
    if not env.get('RUST_TREE'): raise ValueError('RUST_TREE is required for Rust comparisons')
    evidence.update(rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    if mode=="proof-bits":
        from proof_bits import verify
        return verify(run,evidence)
    if mode=="provider-bench":
        from provider_bench import measure
        return measure(evidence)
    if mode=="constant-bench":
        from constant_bench import measure
        return measure(run,evidence)
    if mode=="style-bench":
        from measure import style_measure
        return style_measure(run,evidence)
    if mode=="bench":
        from measure import measure
        return measure(run,evidence)
    stage=evidence['rung2']=dict(commands=[])
    from native_controls import targets
    stage['target_pairs']=targets(run)
    from stage import prepare,tree,rust
    prepare()
    out=work/'answers.json'
    out.unlink(missing_ok=True)
    (work/'queries.json').unlink(missing_ok=True)
    from integrate import build_adapter
    from adapter.install import link
    libdir=build_adapter(stage)
    driver=work/'style-state'
    run('rustc','--edition=2021','-O','oracle/style-state.rs','--extern',
        'web_bindings_adapter='+str(libdir/'libweb_bindings_adapter.rlib'),'-L',work,'-o',driver)
    log=work/'style-counts'
    with log.open('w') as counts:
        trial=subprocess.run([driver,'1000000'],stdout=subprocess.PIPE,stderr=counts,text=True)
    stage['commands'].append('$TMPDIR/style-state 1000000')
    if trial.returncode: raise RuntimeError(log.read_text()[-3000:])
    assert list(map(json.loads,trial.stdout.splitlines()))==json.loads(Path('oracle/style-cases.json').read_bytes())
    passed,bad,inserted,refused=json.loads(log.read_text())
    assert passed+bad==inserted+refused==1_000_000 and min(bad,refused)>0
    stage['style_state']=dict(seed="d8c5040ada33fa75",published=passed,invalid_css=bad,
                              inserted=inserted,invalid_tokens=refused,vectors=len(trial.stdout.splitlines()))
    generated=work/'generated.json'
    generated.unlink(missing_ok=True)
    try:
        link(tree,rust)
        print(run('cargo','test','--manifest-path',tree/'Cargo.toml','--offline','--locked','-p','exact-static-web','--lib','harvest_web_bindings',
                  env=dict(env,WEB_LIB_DIR=str(libdir),WEB_GENERATED=str(generated),WEB_VECTORS=str(out),WEB_QUERIES=str(work/'queries.json'),CARGO_TARGET_DIR=str(work/'test'))))
    finally:
        for file in ('build.rs','src/lib.rs'):
            shutil.copyfile(rust/'web'/file,tree/'web'/file)
    stage['generated']=json.loads(generated.read_bytes())
    assert stage['generated']['inputs_per_entry']>=1_000_000
    assert stage['generated']['stack']['programs']>=1_000_000
    assert stage['generated']['target']==stage['target_pairs']['arch']
    query=Path('oracle/queries.json')
    raw=(work/'queries.json').read_bytes()
    if mode=='harvest':
        tmp=query.with_suffix('.partial')
        tmp.write_bytes(raw)
        tmp.replace(query)
    assert raw==query.read_bytes()
    stage['queries']=len(json.loads(raw))
    rows=json.loads(out.read_bytes())
    vector=Path('oracle/vectors.json')
    if mode=='harvest': vector.write_bytes(out.read_bytes())
    assert rows and rows==json.loads(vector.read_bytes())
    replay(body,rows)
    stage['wasm_calls']=int(run('node','oracle/wasm.mjs',work/'webbindings.wasm'))
    import re
    stage['bypass_rejected']=[]
    for name in re.findall(r'@export_abi\s+pub fn (web_binding\w+)',body):
        cmd=['node','oracle/wasm.mjs',work/'webbindings.wasm','laser_'+name]
        result=subprocess.run(cmd,capture_output=True,text=True)
        assert result.returncode and 'AssertionError' in result.stderr,(name,result.stderr[-500:])
        stage['commands'].append(clean(shlex.join(list(map(str,cmd)))))
        stage['bypass_rejected'].append(name)
    from native_controls import controls
    controls(run,stage)
    def mutation_probe(unit):
        source=work/'mutated.lsrk'
        source.write_text(with_limits(unit))
        wasm=work/'mutated.wasm'
        run(laser,'build',source,'--release','--lean','--target=wasm32','-o',wasm)
        cmd=['env','BINDINGS_LIMITS=1','node','oracle/wasm.mjs',wasm]
        stage['commands'].append(clean(shlex.join(list(map(str,cmd)))))
        return subprocess.run(cmd,capture_output=True,text=True)
    baseline=mutation_probe(body)
    assert baseline.returncode==0, baseline.stderr
    stage['mutation_wasm_calls']=int(baseline.stdout)
    stage['audit_faults']=[]
    for index,(old,new) in enumerate(audit_faults):
        mutated=audit_mutant(body,index)
        result=mutation_probe(mutated)
        assert result.returncode and 'AssertionError' in result.stderr,(index,old,result.stderr[-500:])
        row=dict(id=f'M{index}' if index<14 else f'N{index-13}',old=old,new=new,wasm='refused')
        if index in (1,3,7,16,19,23,25):
            replay(mutated,rows,mutation=True)
            row['replay']='refused'
        stage['audit_faults'].append(row)
        print('Refused',row['id'],flush=True)
    (work/'replay.lsrk').write_text(body+'\n'+tests(rows))
    stage['mutations']=[]
    for old,new in [
        ('if not web_style_declare(edit declared:, style:)', 'if not web_style_declare(edit declared:, style: 0)'),
        ('name:, value:): return -2', 'name:, value: name): return -2'),
        ('edit bytes:, style:, text:): return -2','edit bytes:, style: 0, text:): return -2'),
        ('web_style_set_link(edit css:', 'web_style_add_static(edit css:'),
        ('web_style_paint(edit paint:, css:, site:)', 'web_style_paint(edit paint:, css:, site: 0)'),
        ('if not web_style_add_static(edit css:, edit bytes:, text:)', 'if not web_style_set_link(edit css:, edit bytes:, text:)'),
        ('if order==0: return a.id<b.id','if order==0: return a.id>b.id'),
        ('if pending and base_compare(a: value, b: b"nav")>=0','if pending and base_compare(a: value, b: b"nav")>0'),
        ('cacheRefuse();','cacheAccept();'),('first==buf.len','first!=buf.len'),('buf.len>dst.len','buf.len>=dst.len'),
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
        ('nodes[i*4+3]==1','nodes[i*4+3]==2'),('n==16: return 17','n==15: return 17'),
        ('node._row=row;', 'node._row=bad;'),('let bindingVersions=Array(', 'let wrong=Array('),
        ('nodes>=48','nodes>48'),('field.arg0!=1','field.arg0!=2'),('if routes[i]==name','if routes[i]!=name'),
        ('remove persist from','remove bad from'),('result== -7','result== -6'),('marks.at(id)!=0','marks.at(id)==0'),
        ('let zero=(bits&0x7fffffffffffffff)==0','let zero=bits==0'),
        ('if x>CE_INF: return a','if x>CE_INF: return CE_NAN'),
        ('if y>CE_INF: return b','if y>CE_INF: return CE_NAN'),
        ('return a|quiet','return a'),('return b|quiet','return b'),
        ('if key==128: break','if key==128: return -2'),
        ('target=row.target','target=0xffffffffffffffff'),
        ('return wide+2','return wide'),
        ('count-ready-1','count-ready-0'),('if depth>=64: return 0','if depth>=63: return 0'),
        ('if status==106 and id<slots','if status==105 and id<slots'),
        ('if status==107 and id<plan','if status==105 and id<plan'),
        ('if id!=depth: return 0','if id==depth: return 0'),
        ('if facts.len==0: return -10','if facts.len==0: return -11'),
        ('kept(\'n','made(\'n'),('if b==37: return flags','if b==38: return flags'),
        ('if id==47: bits+=8','if id==48: bits+=8'),
        ('if kind==1: return tag==2 and payload==0','if kind==1: return true'),
        ('if retained or (flags&4)!=0','if not retained or (flags&4)!=0')]:
        assert old in body
        mutated=body.replace(old,new,1)
        result=mutation_probe(mutated)
        assert result.returncode and 'AssertionError' in result.stderr,(old,result.stderr[-500:])
        stage['mutations'].append([old,new])
    if mode!='harvest':
        from sweep import verify
        stage['parts_sweep_sha256']=verify()
    stage=evidence['rung3']=dict(commands=[],complete=False)
    if mode=='check':
        from integrate import integration
        from control import compare,compare_suites
        complete=integration(stage)
        Path('integration.json').write_text(json.dumps(stage,indent=2)+'\n')
        if not complete:
            evidence['stock']=compare()
            if 'exact-static-web' in evidence['stock']:
                pair={k:evidence[k] for k in ('compiler_pin','rust_pin','rustc','host')}
                pair.update(sha256=stage['sha256'],linked=stage['isolated_pair'],
                            stock=evidence['stock']['exact-static-web']['isolated_pair'])
                Path('matrix-repeats.json').write_text(json.dumps(pair,indent=2)+'\n')
            stage['comparison']=compare_suites(stage,evidence['stock'])
            Path('integration.json').write_text(json.dumps(stage,indent=2)+'\n')
            print('Comparison matched stock. Unmodified suites still failed.',flush=True)

if __name__=='__main__':
    try: main()
    except Exception as exc:
        evidence['failures'].append(clean(str(exc) or repr(exc)))
        raise
    finally:
        if mode in ('harvest','check','differential'):
            Path('evidence.json' if mode=='check' else 'differential.json').write_text(json.dumps(evidence,indent=2)+'\n')
