"""Perturb each installed adapter separately and run the same gate on Rust fallbacks."""
import hashlib, json, os, resource, shlex, subprocess
from pathlib import Path
import bypass

d=Path(os.environ['TMPDIR'])
log=[]
def command(*args):
    cmd=list(map(str,args))
    log.append(shlex.join(cmd).replace(str(d),'$TMPDIR'))
    return subprocess.check_output(cmd,text=True)

def compile_suite(root, target, driver, build_driver):
    messages=command('cargo','test','--no-run','--offline','--locked','--message-format=json',
                     '--target-dir',target,'--manifest-path',root/'Cargo.toml',
                     '-p','exact-data-seam','-p','exact-logic-abi')
    records=list(map(json.loads,messages.splitlines()))
    if build_driver:
        libs={j['target']['name']:f for j in records for f in j.get('filenames',[])
              if f.endswith(('.rlib','.dylib','.so'))}
        args=['rustc','--edition=2021','-Awarnings','-L',d]
        for directory in sorted({str(Path(f).parent) for f in libs.values()}):
            args.extend(['-L','dependency='+directory])
        for name in ('exact_data_seam','serde_json','exact_plan','exact_num'):
            args.extend(['--extern',name+'='+libs[name]])
        command(*args,'--cfg','seam_overlay','oracle/vectors.rs','-o',driver)
    return suite(records,driver)

def suite(records,driver):
    cmds={'vectors':[driver],'entries':[driver,'entries']}
    for j in records:
        if j.get('executable') and j['profile']['test']:
            cmds[j['target']['name']]=[j['executable'],'--test-threads=1']
    return cmds

def exercise(root, cmds, case, env, expect, method):
    cmd=list(map(str,cmds[case]))
    # Keep a reproducible command for each selection without recording
    # unrelated host environment variables or checkout-specific paths.
    settings=[k+'='+env[k] for k in ('SEAM_RESULT_FAULT','SEAM_STOCK_ENTRY','SEAM_STOCK_MARK','SEAM_TRACE') if k in env]
    log.append(('cd '+shlex.quote(str(root/'data/seam'))+' && '+shlex.join(['env',*settings,*cmd])).replace(str(d),'$TMPDIR'))
    p=subprocess.run(cmd,cwd=root/'data/seam',env=env,capture_output=True,timeout=120)
    if p.returncode:
        assert p.returncode==101 and (b'panicked at' in p.stderr or b'test result: FAILED' in p.stdout), (method,p.returncode,p.stderr[-300:])
        return 'test failure' if b'test result: FAILED' in p.stdout else 'panic'
    if case not in ('entries','vectors'):
        assert b'test result: ok.' in p.stdout and b'ok. 0 passed' not in p.stdout
        return 'same'
    if method in ('encoding//unbase64','auth//loopback_callback'):
        prefix=b'unbase64 ' if method.startswith('encoding') else b'loopback '
        def select(out):
            row,=[x for x in out.splitlines() if x.startswith(prefix)]
            return row
        if select(p.stdout)==select(expect[case]):
            assert p.stdout==expect[case]
            return 'same'
    return 'different answer' if p.stdout!=expect[case] else 'same'

def sweep(methods,normal,negative,expect):
    rows=[row.split('\t') for row in Path('oracle/controls.tsv').read_text().splitlines()]
    probes={key:(case,mode) for key,case,mode in rows}
    assert set(probes)==set(methods) and len(rows)==len(methods)==len(probes)
    required=dict(line.split('\t') for line in Path('oracle/edges.tsv').read_text().splitlines())
    result={}
    errors=[]
    marker=d/'stock-hit'
    clean=os.environ.copy()
    for key in ('SEAM_RESULT_FAULT','SEAM_POISON','SEAM_STOCK_ENTRY','SEAM_TRACE','SEAM_STOCK_MARK'):
        clean.pop(key,None)
    for case in sorted(set(case for case,mode in probes.values())):
        for sub,cmds in [('integrated',normal),('fallback',negative)]:
            assert exercise(d/sub,cmds,case,clean,expect,'baseline')=='same',(case,sub)
    for idx,method in enumerate(methods):
        case,mode=probes[method]
        edges=required[method].split()
        symbol=edges[0] if len(edges)==1 else ''
        selector=f'{idx}:{mode}:{symbol}'
        env=dict(clean,SEAM_RESULT_FAULT=selector)
        observed=exercise(d/'integrated',normal,case,env,expect,method)
        if observed=='same' or (method in ('encoding//unbase64','auth//loopback_callback') and observed!='different answer'):
            errors.append((method,'undetected mutation',observed))
        marker.unlink(missing_ok=True)
        negative_env=dict(env,SEAM_STOCK_ENTRY=str(idx),SEAM_STOCK_MARK=str(marker))
        if method in ('encoding//unbase64','auth//loopback_callback'):
            trace=d/f'stock-trace-{idx}'
            trace.mkdir()
            negative_env['SEAM_TRACE']=str(trace)
        fallback=exercise(d/'fallback',negative,case,negative_env,expect,method)
        if not method.startswith('retirement/'):
            assert marker.read_text()==str(idx),method
        if method in ('encoding//unbase64','auth//loopback_callback'):
            assert (trace/f'{idx}-{symbol}').is_file(),method
        # The gate requires a difference on a changed K answer. Returning
        # the stock answer must fail that very same requirement.
        if fallback!='same':
            errors.append((method,'Rust fallback escaped detection',fallback))
        result[method]=dict(probe=case,selector=selector,observed=observed,stock_refused=fallback=='same')
        if idx%25==0:print('Result controls',idx+1,errors,flush=True)
    assert not errors,errors
    return result

def main():
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    out=d/'evidence.json'
    evidence=json.loads(out.read_text())
    methods=evidence['rung3']['installed']
    normal=compile_suite(d/'integrated',d/'overlay-target',d/'overlay-vectors',False)
    root=bypass.generate(d,methods)
    negative=compile_suite(root,d/'control-target',d/'control-vectors',True)
    expected={'entries':subprocess.check_output([d/'vectors','entries']),'vectors':(d/'vectors.txt').read_bytes()}
    results=sweep(methods,normal,negative,expected)
    refused=sum(row['stock_refused'] for row in results.values())
    print('Rust fallbacks refused',refused,'of',len(methods))
    groups={key:sum(entry['observed']==key for entry in results.values())
            for key in sorted({entry['observed'] for entry in results.values()})}
    evidence['rung3']['result_controls']=dict(installed=len(methods),refused=refused,results=results,
        outcomes=groups,stock_family=[m for m in methods if m.startswith('retirement/')],
        selectors_sha256=hashlib.sha256(Path('oracle/controls.tsv').read_bytes()).hexdigest())
    evidence['commands'].extend(log)
    out.write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__':
    main()
