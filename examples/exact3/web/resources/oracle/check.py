from pathlib import Path as P
import script, regions, shards, plans, walk
import os, sys, json, platform, subprocess, shutil, re, shlex
env=os.environ
work=P(env['TMPDIR'])
web=P(env.get('WEB_RESOURCES_ORIGIN','.')).resolve().parent
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
stage={'commands':[]}
report=dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform(), rung1=stage)

def run(*args, reject=False, **kw):
    cmd=shlex.join(str(a) for a in args)
    for key in ['TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR']:
        if env.get(key): cmd=cmd.replace(env[key],'$'+key)
    stage['commands'].append(cmd)
    print(cmd[:150],flush=True)
    p=subprocess.run(args,text=True,capture_output=True,**kw)
    if bool(p.returncode)!=reject: raise RuntimeError(cmd+'\n'+p.stdout[-3000:]+p.stderr[-3000:])
    return p.stdout

def harvest():
    src=P(env['RUST_TREE'])/'web/src'
    for name,path,fn in [('each','resource','each_runtime'),('replace','events','replace_once')]:
        data=(src/(path+'.rs')).read_text()
        i=data.index('pub(crate) fn '+fn+'(')
        (work/(name+'.rs')).write_text(data[i:data.index('\n}',i)+2]+'\n')
    shutil.copy('oracle/hooks.rs',work)
    run('rustc','--edition=2021',work/'hooks.rs','-o',work/'hooks')
    vectors=run(work/'hooks')
    path=P('oracle/hooks.tsv')
    if mode=='harvest': path.write_text(vectors)
    assert path.read_text()==vectors

def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in s)+'"'

def tests():
    for i,line in enumerate(P('oracle/hooks.tsv').read_text().splitlines()):
        flat,scoped,s,code,data=line.split('\t')
        s,data=map(bytes.fromhex,[s,data])
        code=int(code)
        n=code if code>=0 else len(s)+128
        test=f'''pub fn test_web_resources_each_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,{max(n,1)}]=fixed_new()
\tlet source={lit(s)}
\tlet got=web_resource_each_runtime(source:, flat: {flat}, scoped: {scoped}, edit dst: buf.as_mut_slice().take_mut({n}))
\tif got!={code}: return false
'''
        if code>0:
            test+=f'''\tif not buf.as_slice().eq_at(0,{lit(data)}): return false
\treturn web_resource_each_runtime(source:, flat: {flat}, scoped: {scoped}, edit dst: buf.as_mut_slice().take_mut({n-1}))==-1
'''
        elif code<0:
            test+=f'''\tvar why: FixedArray[u8,{len(data)}]=fixed_new()
\tif web_resource_hook_error(reason: {-code}, edit dst: why.as_mut_slice())!={len(data)}: return false
\treturn why.as_slice().eq_at(0,{lit(data)})
'''
        else: test+='\treturn true\n'
        yield test.replace('facets no_gc, fuel','facets fuel') if code<0 else test
    yield '''pub fn test_web_resources_bad_input() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,1]=fixed_new()
\tif web_resource_each_runtime(source: b"\\xff", flat: 0, scoped: 0, edit dst: buf.as_mut_slice())!=-2: return false
\tif web_resource_each_runtime(source: b"", flat: 2, scoped: 0, edit dst: buf.as_mut_slice())!=-3: return false
\treturn web_resource_each_runtime(source: b"", flat: 0, scoped: 2, edit dst: buf.as_mut_slice())==-3
'''

def laser_test(path, expected, reject=False):
    result=json.loads(run(laser,'test',path,'--json','--pilot-fuel','200000000',
                          '--native-timeout-ms','3600000',reject=reject))
    assert result['test_report_version']==2 and not result['entry_errors'],result
    entry,=result['entries']
    assert P(entry['path']).resolve()==path.resolve() and entry['status']=='complete',entry
    assert len(entry['tests'])==expected and all(
        t['status']==('failed' if reject else 'passed') for t in entry['tests']),entry
    assert result['ok']==(not reject)
    return result

def prepare():
    base=P('vendor/base/007')
    newest=max(d for d in (web.parent/'base/snapshot').iterdir() if d.name.isdigit())
    for p in base.glob('*.lsrk'):
        assert p.read_bytes()==(newest/p.name).read_bytes()
        print(p.name, 'matches snapshot',newest.name, flush=True)
        shutil.copy(p,work)
    # The plan reader certifies no_alloc through base_validate only within
    # one module. Keep text and walk together for this isolated graph.
    active=web/'active'
    auth=(active/'auth.lsrk').read_text()
    helper=auth[auth.index('fn web_active_index'):auth.index('@export_abi',auth.index('fn web_active_index'))]
    parts=[(base/'text.lsrk').read_text()]
    parts.extend((active/line).read_text() for line in (active/'order').read_text().splitlines()
                 if line.startswith('vendor/plan/'))
    parts.extend([helper,(active/'walk.lsrk').read_text()])
    (work/'text.lsrk').write_text('\n'.join(parts))
    shutil.copy(web/'shared/plan_view.lsrk',work)
    shutil.copy(web/'types.lsrk',work)
    shutil.copy(web/'routing/bytes.lsrk',work)
    expressions=web/'expressions'
    (work/'number_rows.lsrk').write_text((expressions/'number_rows.lsrk').read_text()+'\n'+
                                         (expressions/'expr_script.lsrk').read_text())
    events=web/'events'
    edits=(events/'edits.lsrk').read_text()
    first=edits.index('@export_abi\npub fn web_events_hook_error(')
    last=edits.index('@export_abi',first+1)
    put=(events/'bytes.lsrk').read_text().split('fn web_events_copy(')[0]
    diagnostic=(events/'diagnostic.lsrk').read_text().splitlines()
    diagnostic.sort(key=lambda s: not s.startswith('from '))
    (work/'diagnostic.lsrk').write_text('\n'.join(diagnostic)+'\n'+put+edits[first:last])
    sanitize=(web/'sanitize/sanitize.lsrk').read_text()
    start=sanitize.index('fn web_sanitize_append(')
    end=sanitize.index('@export_abi\npub fn web_escape_inline_style')
    (work/'sanitize.lsrk').write_text('from "text.lsrk" import base_validate\n'+sanitize[start:end])
    form=(web/'expressions/expr_print.lsrk').read_text().split('@export_abi\npub fn web_expr_conditional')[0]
    put=(web/'expressions/number_rows.lsrk').read_text()
    put=put[put.index('fn web_expressions_put'):put.index('fn web_expressions_hook')]
    (work/'expr_print.lsrk').write_text('from "text.lsrk" import base_validate\n'+form+put)
    src=work/'webresources.lsrk'
    body='\n'.join(p.read_text() for p in sorted(P('.').glob('*.lsrk')))
    body+='\n'+P('oracle/adapter/siblings.lsrk').read_text()
    lines=body.replace('from "walk.lsrk"', 'from "text.lsrk"').splitlines()
    body='\n'.join([s for s in lines if s.startswith('from ')]+[s for s in lines if not s.startswith('from ')])+'\n'
    src.write_text(body)
    return src,body

def vectors():
    cases=list(tests())+list(script.cases(lit))+list(regions.cases(lit))+list(shards.cases(lit))+list(plans.cases(lit))
    for file in sorted(P('oracle').glob('*.lsrk')):
        cases.extend('pub fn test_web_'+t for t in file.read_text().split('pub fn test_web_')[1:])
    if mode!='audit':
        for file in sorted(P('oracle/guards').glob('*.lsrk')):
            cases.extend('pub fn test_web_'+t for t in file.read_text().split('pub fn test_web_')[1:])
    return cases

def main():
    global stage
    src,body=prepare()
    if mode=='stage': return
    if mode!='replay':
        report['rustc']=run('rustc','--version').strip()
        harvest()
        script.harvest(work,run,mode)
        regions.harvest(work,run,mode)
        shards.harvest(work,run,mode)
    if mode!='replay':
        for target in ['native64','wasm32']:
            result=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
            assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
            approved=result['lean_approved_sites']
            stage[target]=dict(approved=approved,residual=result['lean_total_sites']-approved)
        run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libresources.a')
        run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'resources.wasm')
    if mode!='replay':
        stage['wasm_runtime']=json.loads(run('node','oracle/wasm.mjs',work/'resources.wasm'))
    if mode not in ('bench','replay'):
        stage['reference']=plans.collect(mode=='plans')
    if mode=='bench':
        shutil.copy('oracle/bench.rs',work)
        run('rustc','--edition=2021','-O',work/'bench.rs','-L',work,'-lstatic=resources','-o',work/'bench')
        samples=run('python3','-B','oracle/rss.py',work/'bench')
        print(samples)
        P('baseline.txt').write_text(samples)
        return
    stage=report['rung2']={'commands':[]}
    replay=work/'replay.lsrk'
    cases=vectors()
    replay.write_text(body+'\n'+'\n'.join(cases))
    stage['vectors']={f.stem:len(f.read_text().splitlines()) for f in sorted(P('oracle').glob('*.tsv'))}
    result=laser_test(replay,len(cases))
    assert result['ok'] and result['passed']==len(cases) and result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'],arms=result['arms'])
    print({k:v for k,v in result.items() if k!='entries'},flush=True)
    if mode=='replay': return
    import pilot
    pilot.build(work,run)
    check_faults(cases)
    stage['bytecode']=walk.compare(work,run)
    run('python3','-B','oracle/adapter/install.py',mode)
    report['overlay']=json.loads((work/'overlay.json').read_text())
    if mode not in ('harvest','plans'):
        import record
        report['audit']=record.validate()

def check_faults(cases):
    faults=[('id: 52)==none','id: 53)==none','outlet()'),('selected[r]!=i','selected[r]==i','shell()'),('op>=53','op>53','pane()'),('ends[i]=used','ends[i]=0','inputs()'),('wanted: u32=34','wanted: u32=6','walk()'),('level==0: level=2','level==0: level=3','plan_tag_73'),('session==1 and uses==1','session==1 or uses==1','plan_keys_3'),
            ('web_escape_inline_script(raw: scratch.take(as_u32(n)),','web_escape_inline_script(raw: scratch.take(as_u32(n)-1),','plan_quote_6'),
            ('tag.len==6 and tag.eq_at','tag.len==6 or tag.eq_at','property()'),('code==31: return web_expr_print','code==99: return web_expr_print','fragment_31'),('code==6:', 'code==16:', 'projection_decisions()'),('control==2','control==3','nodes()'),('hit!=n','hit==n','each_3'),('level>6','level>=6','heading()'),
            ('b==126','b==127','substitute_5'),('flags>7','flags>=7','region_15'),('order[a]==order[b] and a>b','order[a]==order[b] and a<b','view_rows')]
    faults.extend([('cursor!=args.len: return -3','false: return -3','region_tail'),
                   ('selected==1 and empty==1','selected==1 or empty==1','skip'),
                   ('instances==1: flags=flags|instances_bit','instances==0: flags=flags|instances_bit','scope'),
                   ('cold!=0: return -3','false: return -3','slot_inputs')])
    for old,new,case in faults:
        name='test_web_resources_'+case.removesuffix('()')
        chosen,=[t for t in cases if 'pub fn '+name+'(' in t]
        (work/'chosen.k').write_text(chosen)
        args=[work/'pilot',work,'chosen.k']
        assert run(*args).strip()=='passed 1'
        refusal=run(*args,old,new,reject=True)
        assert refusal.startswith('refused '+name+' '),refusal
    stage['mutations_refused']=len(faults)
    stage['faults']=faults

if __name__=='__main__':
    try:
        main()
    except Exception as e:
        report['failure']=str(e)
        raise
    finally:
        if mode in ('check','harvest','integrate','plans'): P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
