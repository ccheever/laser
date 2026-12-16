"""Install in a disposable tree. No edits to tests, fixtures or the pin."""
from collections import Counter
import os,json,re,shutil,subprocess,sys
from pathlib import Path
from .install import install
from . import stock
from differential import example

def summarize(package,code,text,work):
    parts=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text)[1:]
    targets=0
    totals=Counter()
    for part in parts:
        rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',part,re.M)
        if rows:
            targets+=1
            a,b,c=map(int,rows[-1])
            totals.update(passed=a,failed=b,ignored=c)
    result=dict(totals,exit=code,targets=targets)
    if code:
        output=Path('oracle/failures')/(package+'.txt')
        output.parent.mkdir(exist_ok=True)
        sections=[p for p in parts if 'test result: FAILED' in p or 'error: doctest failed' in p]
        failure=''.join(stock.annotate_nested(part) for part in sections) or text
        failure=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',failure)
        failure=failure.replace(str(work),'$TMPDIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
        failure=failure.replace(str(Path.cwd()),'$GROUP').replace(str(Path.home()),'$HOME')
        output.write_text('\n'.join(line.rstrip() for line in failure.splitlines()).strip()+'\n')
        result['output']=str(output)
    print(package,result,flush=True)
    return result

def observe(t):
    # Test-only instrumentation immediately after each successful ABI call.
    path=t/'web/records-k/lib.rs'
    code=path.read_text()
    def trace(m):
        marker=''
        needles={'web_records_plan':'box-shadow','web_records_table':'probe','web_records_inputs':'probe','web_records_diag_part':'probe'}
        if m[1] in needles:
            marker="""
    if out_ret>0 && std::env::var_os("WEB_RECORDS_ANSWER").is_some() {
        let needle=b"%s";
        if let Some(pos)=dst[..out_ret as usize].windows(needle.len()).position(|w| w==needle) {
            dst[pos]=b'X';
        }
    }""" % needles[m[1]]
        if m[1] in ('web_records_refusal','web_records_compiler_refusal','web_usage'):
            marker="""
    if out_ret>=0 && std::env::var_os("WEB_RECORDS_MARK").is_some() {
        let needle=b"No site is published.";
        let pos=dst[..out_ret as usize].windows(needle.len()).position(|w| w==needle).unwrap();
        dst[pos]=b'X';
    }"""
        return m[0]+marker+'\n    if let Some(path)=std::env::var_os("WEB_RECORDS_TRACE") { use std::io::Write; let mut f=std::fs::OpenOptions::new().append(true).open(path).unwrap(); let line=format!("{}\\t'+m[1]+'\\n",std::thread::current().name().unwrap_or("-")); f.write_all(line.as_bytes()).unwrap(); }'
    code,n=re.subn(r'pub fn (web_\w+)\([^\n]+\{[^}]*?let st = unsafe \{[^\n]+\n    LaserError::from_status\(st\)\?;',trace,code)
    assert n==len(re.findall(r'pub fn web_',code)), n
    path.write_text(code)

def integration(work,rust,run,full=True):
    t=work/'reference'
    for f in ('build_record.rs','provenance.rs','diagnostic.rs','lib.rs','plan.rs'):
        shutil.copy(rust/'web/src'/f,t/'web/src'/f)
    for f in ('web_records_harvest.rs','web_records_receipt.rs','web_records_fields.rs'):
        (t/'web/src'/f).unlink(missing_ok=True)
    (t/'web/src/web_records_stage_trace.rs').unlink(missing_ok=True)
    trace=work/'calls.tsv'
    trace.write_text('')
    env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"')
    prefix=['python3',str(Path('oracle/offline.py').resolve())] if sys.platform=='linux' else []
    for key in ('WEB_RECORDS_ANSWER','WEB_RECORDS_MARK','WEB_RECORDS_SKIP','WEB_RECORDS_DISCARD','WEB_RECORDS_TRACE'):
        env.pop(key,None)
    summary={}
    def invoke(tag,cmd,env):
        log=work/(tag+'.log')
        server=tag in ('stock-exact-sdui-server','exact-sdui-server')
        runner=prefix+['--bind-only'] if server and prefix else prefix
        with log.open('w') as f:
            p=run(runner+cmd,t,stdout_file=f,stderr=subprocess.STDOUT,ok=False,env=env)
        text=log.read_text(errors='replace')
        summary[tag]=summarize(tag,p.returncode,text,work)
        if server:
            demo='sdui_demo_runs_all_three_routes_live_in_chromium_with_zero_csp_errors'
            verdict,=re.findall(r'^test '+demo+r' \.\.\. (ok|FAILED)$',text,re.M)
            summary[tag]['demo']=dict(test=demo,outcome=verdict,
                runner='offline-bind-only' if prefix else 'native',
                playwright=(t/'node_modules/playwright-core').exists(),
                chrome=any(Path(p).is_file() for p in (env.get('CHROME',''),'/usr/bin/google-chrome')))
            if not p.returncode:
                Path('oracle/failures',tag+'.txt').unlink(missing_ok=True)
        return text
    test=['cargo','test','--offline','--locked','--no-fail-fast','-p']
    flags=['--','--test-threads=2']
    if full:
        baseline=Path('../oracle/failures/stock-exact-static-web.txt')
        stock_web=baseline.read_text()
        stock.check_parser(stock_web)
        stock_server=invoke('stock-exact-sdui-server',test+['exact-sdui-server']+flags,env)
        assert summary['stock-exact-sdui-server']['targets']>0
    install(t,work/'abi',run)
    observe(t)
    example(t,rust)
    from . import live
    diag=live.diagnostics(t,rust)
    original=live.add(t)
    vec=work/'live.json'
    vec.unlink(missing_ok=True)
    invoke('carriers',test+['exact-static-web','--lib','web_records_live']+flags,dict(env,WEB_RECORDS_TRACE=str(trace),WEB_RECORDS_SKIP='',WEB_VECTORS=str(vec),WEB_STAGE_TRACE=str(work/'stage-live.json')))
    carriers=summary['carriers']
    assert carriers['exit']==0 and carriers['passed']==1+len(live.required),carriers
    calls=live.diagnostic_calls(trace)
    live.verify(calls)
    carriers['diagnostic_calls']=calls
    carriers['rejected_rust_bypasses']=[]
    for name in live.required:
        trace.write_text('')
        tag='skip-'+name
        invoke(tag,test+['exact-static-web','--lib','web_records_live_diag']+flags,
               dict(env,WEB_RECORDS_TRACE=str(trace),WEB_RECORDS_SKIP=name))
        check=summary.pop(tag)
        assert check['exit']==0 and check['passed']==len(live.required),check
        try:
            live.verify(live.diagnostic_calls(trace))
        except RuntimeError as err:
            if err.args[1]!=[name]: raise
            carriers['rejected_rust_bypasses'].append(name)
        else:
            raise AssertionError('Accepted Rust bypass for '+name)
    # Verify both directions. A changed K answer must reach the caller.
    # The discard seeds still make every required call, but fail that test.
    for discard in (False,True):
        trace.write_text('')
        tag='discard' if discard else 'marked'
        probe=dict(env,WEB_RECORDS_TRACE=str(trace),WEB_RECORDS_MARK='1')
        if discard: probe['WEB_RECORDS_DISCARD']='1'
        log=work/(tag+'.log')
        with log.open('w') as f:
            p=run(prefix+test+['exact-static-web','--lib','web_records_live_diag']+flags,
                  t,stdout_file=f,stderr=subprocess.STDOUT,ok=False,env=probe)
        text=log.read_text(errors='replace')
        live.verify(live.diagnostic_calls(trace))
        results=re.findall(r'^test .*::web_records_live_diag::(\w+) \.\.\. (ok|FAILED)$',text,re.M)
        assert set(results)=={(name,'FAILED' if discard else 'ok') for name in live.required},text[-1500:]
        assert (p.returncode!=0)==discard
        if discard: assert text.count('discarded K diagnostic')==len(live.required)
        carriers[tag]=dict(results)
    # Demand a marker from each installed answer. Without the marker
    # every assertion must fail, even though the calls still occur.
    for marked in (True,False):
        tag='seams-marked' if marked else 'seams-original'
        probe=dict(env,WEB_RECORDS_ANSWER='1') if marked else env
        with (work/(tag+'.log')).open('w') as f:
            p=run(prefix+test+['exact-static-web','--lib','web_records_answer_']+flags,
                  t,stdout_file=f,stderr=subprocess.STDOUT,ok=False,env=probe)
        text=(work/(tag+'.log')).read_text(errors='replace')
        cases=re.findall(r'^test .*::web_records_answer_(\w+) \.\.\. (ok|FAILED)$',text,re.M)
        names={'plan','table','inputs','parts'}
        assert set(cases)=={(name,'ok' if marked else 'FAILED') for name in names},text[-1200:]
        assert (p.returncode==0)==marked
        if not marked:
            for name in names: assert f'lost K {name} answer' in text
        carriers[tag]=dict(cases)
    invoke('large_refusal',test+['exact-static-web','--lib','web_records_large_refusal','--','--test-threads=1'],env)
    assert summary['large_refusal']['exit']==0 and summary['large_refusal']['passed']==4
    print('Installed diagnostics',calls,carriers['rejected_rust_bypasses'],flush=True)
    (t/'web/src/diagnostic.rs').write_text(diag)
    trace.write_text('')
    summary['carriers']['matched']=live.finish(t,original,vec)
    expected=json.loads((work/'stage.json').read_text())
    assert json.loads((work/'stage-live.json').read_text())==expected
    summary['carriers']['stage_trace']=expected
    invoke('provenance',test+['exact-static-web','--lib','provenance::tests::']+flags+['--include-ignored'],dict(env,WEB_RECORDS_TRACE=str(trace)))
    calls=Counter()
    tests=set()
    for line in trace.read_text().splitlines():
        case,entry=line.split('\t')
        if case.startswith('provenance::tests::'):
            tests.add(case)
        calls[entry]+=1
    summary['provenance'].update(calls=dict(sorted(calls.items())),observed=sorted(tests))
    expected_cases={'provenance::tests::'+name for name in re.findall(
        r'^#\[test\]\n(?:#\[.*?\]\n)*fn (\w+)\(', (rust/'web/src/provenance_tests.rs').read_text(),re.M)}
    assert summary['provenance']['exit']==0 and len(tests)==summary['provenance']['passed']
    assert expected_cases and tests==expected_cases,expected_cases^tests
    text=invoke('differential',['cargo','run','--offline','--locked','-p','exact-static-web','--example','web_records_diff'],env)
    matches=re.findall(r'^compared (\[.*?\])$',text,re.M)
    diff=summary['differential']
    fields=['key','why','build_record_why','compiler_refusal','refusal','usage','filename','inline','ceiling','table','inputs','diagnostic_parts']
    assert diff['exit']==0 and len(matches)==1,diff
    counts=json.loads(matches[0])
    assert counts==[1000000]*len(fields) and re.findall(r'^grid (\d+)$',text,re.M)==['5600'],counts
    diff.update(seed=0x5eed,each=1000000,matched=dict(zip(fields,counts)),diagnostic_grid=int(re.search(r'^grid (\d+)$',text,re.M)[1]))
    print('Differential',diff,flush=True)
    (t/'web/examples/web_records_diff.rs').unlink()
    if not full: return summary
    for package in ['exact-static-web','exact-sdui-server']:
        text=invoke(package,test+[package]+flags,env)
        base=stock_web if package=='exact-static-web' else stock_server
        comparison=stock.compare(text,base,summary[package].get('failed',0))
        summary[package]['comparison']=comparison
        print(package,'vs stock',comparison,flush=True)
        if 'error: doctest failed' in text:
            invoke(package+'-doc-retry',test+[package,'--doc'],env)
    return summary
