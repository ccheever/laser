"""Reproduce the two native development failures and check the portable writer."""
import re
import subprocess

def command(label, selected):
    args='cargo test --offline --locked --no-fail-fast -p exact-core-engine'.split()
    args+=['--features','exact-core-engine/app-modules,exact-core-engine/ibex-carrier',
           '--features','exact-core-engine/development']
    return args+(['--lib','clipboard'] if label.endswith('-clipboard') else selected)

def summarize(record,label,args,out,status):
    run=record['runs'][label]={'cmd':' '.join(args),'exit':status}
    results=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',out)
    for i,k in enumerate(('passed','failed','ignored')):
        run[k]=sum(int(row[i]) for row in results)
    print(label,run['passed'],'passed',run['failed'],'failed',flush=True)
    run['failures']=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',out,re.M))
    assert len(run['failures'])==run['failed']
    if label.endswith('-clipboard'):
        run['RUSTFLAGS']=''
        assert status==0 and run['passed']>=2 and not run['failed'],out[-1800:]
        for name in ('authored_tests_record_committed_clipboard_text_in_order',
                     'clipboard_package_writes_share_the_committed_command_order'):
            assert f'::tests::{name} ... ok' in out
    else:
        run['panic']=sorted(re.findall(r'panicked at (engine/core-engine/src/development/tests\.rs:(?:84|137):68:\n.*?implement missing format-7 constructs: .*?)\n',out))
        assert status==101 and run['passed'] and run['failed']==len(run['panic'])==2,out[-2400:]
    if label.startswith('adapter-'):
        stock=record['runs'][label.replace('adapter-','stock-')]
        assert run==stock,(run,stock)

def exercise(tmp,tree,env,arm,record,selected):
    for suffix in ('development','clipboard'):
        label=arm+'-'+suffix
        args=command(label,selected)
        print(label,' '.join(args),flush=True)
        e=env.copy()
        if suffix=='clipboard':
            e['RUSTFLAGS']=''
            if arm=='adapter':
                (tmp/'portable.log').unlink(missing_ok=True)
                e['CE_DATA_TRACE']=str(tmp/'portable.log')
        p=subprocess.run(args,cwd=tree,env=e,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (tmp/(label+'.log')).write_text(p.stdout)
        summarize(record,label,args,p.stdout,p.returncode)
    if arm=='adapter': clipboard(tmp,record)

def clipboard(tmp,record):
    seen={line.split(' ')[0] for line in (tmp/'portable.log').read_text().splitlines()
          if line.endswith(' ce_take_clipboard_writes')}
    assert {f'development::tests::{name}' for name in (
        'authored_tests_record_committed_clipboard_text_in_order',
        'clipboard_package_writes_share_the_committed_command_order')} <= seen
    record['clipboard_calls']=sorted(seen)

def worker(trace,record):
    methods=sorted({line.split(' ')[1] for line in trace.read_text().splitlines() if line.startswith('exact.engine ')})
    assert 'ce_deliver_reply' in methods and 'ce_check_reply_admitted' in methods
    record['worker_thread']=methods
