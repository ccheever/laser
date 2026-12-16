import hashlib, json, os, platform, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
D = Path(env['TMPDIR'])
L = env['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'all'
report = dict(compiler_pin=env.get('K_PIN') or env['LASER_PIN'], host=platform.platform(),
              commands=[], failures=[], mode=mode)
def run(*args, fail=False, cwd=None):
    cmd = list(map(str,args))
    desc = shlex.join(cmd)
    for k in ('RUST_TREE','LASER','TMPDIR','CARGO_TARGET_DIR'):
        if env.get(k):
            desc = desc.replace(env[k], '$'+k)
    print(desc,flush=True)
    p = subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    report['commands'].append(dict(command=desc,exit=p.returncode))
    if (p.returncode!=0)!=fail:
        print(p.stdout[-4000:])
        raise RuntimeError(desc+'\n'+p.stdout[-4000:])
    return p.stdout

def harvest():
    tree = Path(env['RUST_TREE'])
    report.update(rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    shutil.copy(tree/'web/src/live_reader.rs',D)
    shutil.copy('oracle/reader.rs',D)
    run('rustc','--edition=2021','-O','--crate-name=exact_markdown','--crate-type=rlib',
        tree/'markdown/src/lib.rs','-o',D/'libexact_markdown.rlib')
    run('rustc','--edition=2021','-O',D/'reader.rs','--extern',
        'exact_markdown='+str(D/'libexact_markdown.rlib'),'-o',D/'reader')
    answers=run(D/'reader')
    file=Path('oracle/prepare.tsv')
    if mode=='record': file.write_text(answers)
    assert file.read_text()==answers, 'Rust reader vectors changed'

def replay():
    tests=''
    for i,row in enumerate(Path('oracle/prepare.tsv').read_text().splitlines()):
        old,size,answer=row.split()
        tests+=f'''
pub fn test_web_active_prepare_{i}() -> bool:
	facets fuel
	var data: FixedArray[u8,16384]=fixed_new()
	for j in 0..<16384: data[j]=7
	let n=web_active_reader_prepare(old: {old}, size: {size}, edit data: data.as_mut_slice())
	if n!={answer}: return false
	for j in 0..<16384:
		var expected: u8=7
		if j>={old} and as_i64(j)<n: expected=0
		if data[j]!=expected: return false
	return true
'''
    tests+='''
pub fn test_web_active_reader_edges() -> bool:
	var dst: FixedArray[u8,12]=fixed_new()
	var w: FixedArray[u32,8192]=fixed_new()
	if not web_active_reader_forbidden(role: 2, atom: 0, linked: false): return false
	if not web_active_reader_forbidden(role: 0, atom: 1, linked: false): return false
	if not web_active_reader_forbidden(role: 0, atom: 0, linked: true): return false
	if web_active_reader_prepare(old: 13, size: 1, edit data: dst.as_mut_slice())!=-3: return false
	if web_active_reader_prepare(old: 0, size: 13, edit data: dst.as_mut_slice())!=-1: return false
	if web_active_reader_prepare(old: 12, size: 12, edit data: dst.as_mut_slice())!=12: return false
	if web_active_reader_parse(text: b"x", edit w: w.as_mut_slice().take_mut(0), edit dst: dst.as_mut_slice())!=-1: return false
	if web_active_reader_parse(text: b"x", edit w: w.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(10))!=-1: return false
	if web_active_reader_parse(text: b"x", edit w: w.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(11))!=-1: return false
	if web_active_reader_parse(text: b"x", edit w: w.as_mut_slice(), edit dst: dst.as_mut_slice())!=12: return false
	return web_active_reader_size(0)==0
'''
    for i,row in enumerate(Path('oracle/parse.tsv').read_text().splitlines()):
        x,y=row.split(':')
        n=-1 if y=='-' else len(y)//2
        words=min(1048576,8192+len(x)*50)
        tests+=f'''
pub fn test_web_active_parse_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{max(n,16384 if len(x)>2048 else 1024)}]=fixed_new()
	var w: FixedArray[u32,{words}]=fixed_new()
	let n=web_active_reader_parse(text: {lit(x)}, edit w: w.as_mut_slice(), edit dst: dst.as_mut_slice())
	if web_active_reader_size(n)!={max(0,n)}: return false
'''
        if n<0: tests+='\treturn n==-2 or n==-3\n'
        else: tests+=f'\treturn n=={n} and dst.as_slice().eq_at(0,{lit(y)})\n'
    return tests

def lit(h):
    return 'b"'+''.join('\\x'+h[i:i+2] for i in range(0,len(h),2))+'"'

def native(name):
    shutil.copy('oracle/'+name+'.rs',D)
    run('rustc','--edition=2021','-Awarnings','-O',D/(name+'.rs'),'--extern',
        'exact_markdown='+str(D/'libexact_markdown.rlib'),'-L',D,'-l','static=webactive','-o',D/name)
    return run(D/name)

def build(src, name):
    unit=D/(name+'.lsrk')
    unit.write_text(src)
    for target in ['native64','wasm32']:
        result=json.loads(run(L,'verify',unit,'--target='+target,'--lean','--json'))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
        n=result['lean_approved_sites']
        report[name+'_'+target]=dict(approved=n,residual=result['lean_total_sites']-n)
    run(L,'build',unit,'--release','--lean','--emit-abi',D,'--static-lib',D/('lib'+name+'.a'))
    flags=['--wasm-shim','oracle/adapter/reader.c','--wasm-opt-size'] if name=='webactive' else []
    run(L,'build',unit,'--release','--lean','--target=wasm32',*flags,'-o',D/(name+'.wasm'))

def test(src, tests, name, faults):
    path=D/(name+'test.lsrk')
    path.write_text(src+tests)
    args=[L,'test',path,'--pilot-fuel','200000000','--native-timeout-ms','3600000','--json']
    result=json.loads(run(*args))
    assert result['ok'] and result['test_report_version']==2 and not result['entry_errors']
    entry,=result['entries']
    assert entry['path']==str(path) and entry['status']=='complete'
    assert all(t['status']=='passed' for t in entry['tests'])
    assert result['passed']==len(entry['tests'])==tests.count('pub fn test_web_')
    entry['path']=path.name
    print(name,result['passed'],result['arms'],flush=True)
    report[name+'_three_arm']=result
    report[name+'_tests']=result['passed']
    if mode in ('test','mutation'): return
    for old,new,case in faults:
        assert src.count(old)==1,old
        path.write_text(src.replace(old,new)+tests)
        refused=run(*args,fail=True)
        bad=json.loads(refused)
        assert not bad['ok'] and not bad['entry_errors'] and bad['failed']>0
        assert bad['entries'][0]['status']=='complete'
        assert any(f['test'].startswith('test_web_active_'+case) for f in bad['failures']),bad['failures']
        report.setdefault('mutations',[]).append([old,new])

def benchmark():
    samples=native('bench')
    report.update(workload='reader prepare 14000 resizes',columns='rust_ns k_ns rust_control_ns checksum',
                  samples=[list(map(int,r.split())) for r in samples.splitlines()],bytes_per_buffer=16384)
    tree=Path(env['RUST_TREE'])
    run('rustc','--edition=2021',tree/'web/build.rs','-o',D/'reference')
    out=D/'reference_out'
    out.mkdir(exist_ok=True)
    run('env','OUT_DIR='+str(out),'RUSTC=rustc',D/'reference',cwd=tree/'web')
    measured=json.loads(run('node','oracle/wasm_bench.mjs',out/'reader.wasm',D/'webactive.wasm'))
    import reader_guard
    report['reader_controls']=reader_guard.check(run,D)
    measured.update(compiler_pin=report['compiler_pin'],rustc=report['rustc'],rust_pin=report['rust_pin'])
    Path('wasm-baseline.json').write_text(json.dumps(measured,indent=4)+'\n')
    Path('baseline.json').write_text(json.dumps(report,indent=2)+'\n')

def templates():
    import ast
    result={}
    for line in Path('templates.lsrk').read_text().splitlines():
        if not line: continue
        key=line.split(':')[0].removeprefix('const WEB_ACTIVE_').lower()+'.js'
        expected=(Path(env['RUST_TREE'])/'web/src'/key).read_bytes()
        assert ast.literal_eval(line.split('=',1)[1])==expected
        result[key]=len(expected)
    assert len(result)==3
    return result

def main():
    if mode not in ('record','record-web','test','bench','publication','integrate','all','check','mutation','verify','sweep'):
        raise ValueError(mode)
    if mode=='sweep':
        import sweep
        report['sweep']=sweep.sweep(D)
        return
    if mode=='record-web':
        import integration
        report['harvested']=integration.harvest(run,True)
        report['build_commands']=integration.commands(run,True)
        import build_cases
        report['build_failures']=build_cases.vectors(D,True)
        return
    if mode in ('publication','integrate','all','check','mutation','verify'):
        import integration, source, vectors, build_cases, auth_guard
        if mode!='mutation':
            if mode in ('all','check','integrate'):
                import joint
                report['joint']=joint.check(run,D)
            if mode!='verify':
                report['js_bytes']=templates()
                report['build_commands']=integration.commands(run,False)
                report['build_failures']=build_cases.vectors(D)
                report['cargo_environment']=build_cases.environment(D,D/'reference')
        if mode not in ('mutation','verify'):
            report['rust_pin']=env['EXACT3_PIN']
            report['rustc']=run('rustc','--version').strip()
            if mode in ('check','all'):
                import suites,compare_test
                report['suite_controls']=compare_test.check()
                integration.reset()
                suites.run_suites(D,integration.tree,True,D/'stock.json')
                for name in ('auth','assigned','dependent','web','probe'):
                    (D/(name+'.log')).replace(D/('stock-'+name+'.log'))
            report['harvested']=integration.harvest(run,False)
        pub=source.source()
        if mode!='mutation':
            build(pub,'publication')
            owner=D/'active_store.lsrk'
            shutil.copy('active_store.lsrk',owner)
            run(L,'build',owner,'--owner','WebActiveStore','--release','--lean','--emit-abi',D,'--static-lib',D/'libpage.a')
            owner=D/'reply_store.lsrk'
            shutil.copy('reply_store.lsrk',owner)
            run(L,'build',owner,'--owner','WebReplyStore','--release','--lean','--emit-abi',D,'--static-lib',D/'libreply.a')
            report['publication_wasm']=json.loads(run('node','oracle/publication.mjs',D/'publication.wasm'))
        test(pub,Path('oracle/resolve.lsrk').read_text()+auth_guard.replay(lit)+build_cases.replay(lit)+vectors.publication(lit)+vectors.statements()+Path('oracle/store.lsrk').read_text()+Path('oracle/control.lsrk').read_text()+Path('oracle/replies.lsrk').read_text(),'publication',[
            ('gates[i]>1','gates[i]>=1','runtime_rust_'),
            ('value: issuer, unique:', 'value: session, unique:', 'runtime_rust_'),
            ('start: at+anchor.len)>=0: return -18','start: at+anchor.len+1)>=0: return -18','runtime_rust_'),
            ('if part==17 or part==18:', 'if part==17 or part==17:', 'writer'),
            ('if not early and kind==0: return pos','if not early and kind!=0: return pos','control_script'),
            ('if i>0 and ids[i]==-1: continue','if i>0 and ids[i]!=-1: continue','reply_state'),
            ('if r.table!=WEB_ACTIVE_BINDING: continue','if r.table==WEB_ACTIVE_BINDING: continue','store'),
            ('b",raw:parsed"','b",raw:parse"','reply_'),
            ('b"resources.map(row=>row.pageLimit?null:row.value)"','b"resources.map(row=>row.value)"','script_'),
            ('b"if(row.reader)patchMarkdown(node,row);else if(row.text!==undefined){"','b"if(row.reader)patchMarkdown(node,row);"','patch_'),
            ('if idle<100 or idle>3600000: return -17','if idle<=100 or idle>3600000: return -17','idle'),
            ('dst[4]=r.closed\n\treturn true','dst[4]=r.closed\n\treturn false','reply_state'),
            ('if ids.len!=3 or params.len!=3','if ids.len!=3 and params.len!=3','reply_rejections'),
            ('if step==1:', 'if step==0:', 'command_1'),
            ('if stages!=0 or uses>1','if stages!=0 or uses>2','capture'),
            ('if snapshot or guarded or trapping:', 'if guarded or trapping:', 'staging'),
            ('if button!=0: return result','if button==0: return result','cold'),
            ('jobs[n]=i','jobs[n]=j','stream_jobs'),
            ('done.status==1','done.status==2','build_failure'),
            ('done.status==1','done.status!=2','build_failure'),
            ('if prop==42 and kind!=11','if prop==42 and kind==11','private_admission'),
            ('dst[used+3]=ins.arg1','dst[used+3]=ins.arg0','walk_0'),
            ('if op==7:\n\t\t\t\tif id>=derives.len','if op==0:\n\t\t\t\tif id>=derives.len','walk_closure')])
        if mode in ('publication','mutation'):
            report['complete']=True
            return
    if mode not in ('test','verify'):
        harvest()
        answers=run(D/'reader','parse')
        assert answers==Path('oracle/parse.tsv').read_text()
    if mode!='test':
        snapshot=sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
        for f in Path('vendor/base').glob('*.lsrk'):
            print(f,snapshot)
            assert f.read_bytes()==(snapshot/f.name).read_bytes()
        report['base']=snapshot.name
    src='\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines() if p.startswith(('vendor/base/','vendor/markdown/')) or p=='live_reader.lsrk')
    if mode!='test':
        build(src,'webactive')
        report['wasm_vectors']=int(run('node','oracle/reader.mjs',D/'webactive.wasm','oracle/parse.tsv'))
    if mode in ('bench','all','check'):
        import timing, source
        if mode=='bench': build(source.source(),'publication')
        report['account_bench']=timing.publication(run,D)
        if mode!='bench': report['store_bench']=timing.owner(run,D)
        benchmark()
        if mode=='bench': return
    if mode not in ('test','verify'):
        report['generated_accepted_refused']=list(map(int,native('fuzz').split()))
    test(src,replay(),'reader',[('count>512','count>513','parse_92'),('size>16384','size>=16384','prepare_3'),
         ('let weight=(flags&1)*700','let weight=(flags&1)*701','parse_7')])
    if mode=='integrate':
        import timing
        report['account_bench']=timing.publication(run,D)
        if mode!='bench': report['store_bench']=timing.owner(run,D)
        report['integrated']=integration.tests(run,False)
        if any('failure' in entry for entry in report['integrated']['suites'].values()):
            raise RuntimeError('Assigned tests failed')
    if mode in ('check','all'):
        import comparison, receipt, sweep
        units={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in
               [D/(name+'.lsrk') for name in ('publication','types','active_fields','reply_fields','active_store','reply_store','webactive')]}
        report['unit_sha256']=units
        Path('oracle/merged.json').write_text(json.dumps(dict(compiler_pin=report['compiler_pin'],
            join=report['joint'],base_snapshot=report['base'],tested_units_sha256=units),indent=2)+'\n')
        result=integration.tests(run,True)
        report["paired"]=result["paired"]
        controls=comparison.compare(D,result)
        report['sweep']=sweep.sweep(D)
        if not receipt.publish(report,result,controls):
            raise RuntimeError('Full Cargo results in integration.json')
    report['complete']=True

if mode=='report':
    import receipt
    sys.exit(0 if receipt.collect(D,run,report) else 1)
try:
    main()
except Exception as e:
    report['failures'].append(str(e) or repr(e))
    raise
finally:
    output=Path('evidence.json') if mode in ('check','all') else D/(mode+'.json')
    output.write_text(json.dumps(report,indent=2)+'\n')
