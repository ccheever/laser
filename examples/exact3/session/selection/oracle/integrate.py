"""Run original test bodies against stock and a runtime-linked session."""
import json, os, re, subprocess, sys
from pathlib import Path
from adapter.install import install, reset
from adapter.bypass import bypass, held

sys.path.insert(0,'vendor/session')
from browser import browser
from counts import totals


def summarize(report):
    for side in ('stock','linked'):
        row=report[side]['compiled']
        summary,=row['summaries']
        values=re.search(r'(\d+) passed; (\d+) failed; (\d+) ignored;',summary).groups()
        row.update(zip(('passed','failed','ignored'),map(int,values)))
        row.pop('unparsed',None)
        row['cases_failed']=sorted(re.findall(r'^    (state::tests::compiled_argument_tests::\w+)$',row.get('output',''),re.M))
        assert len(row['cases_failed'])==row['failed']
        assert len(row['compiled_argument'])==row['passed']
    before,after=report['stock'],report['linked']
    report['comparison']={}
    for name in ('compiled','dependent','assigned','session'):
        a,b=before[name],after[name]
        report['comparison'][name]=dict(
            counts_match=all(a[k]==b[k] for k in ('passed','failed','ignored')),
            new_failures=sorted(set(b['cases_failed'])-set(a['cases_failed'])),
            stock_only=sorted(set(a['cases_failed'])-set(b['cases_failed'])))
    controls=report['bypass']['controls']
    report['bypass']['passed']=len(controls)==4 and all(
        {r['mode'] for r in c['results'] if r['called'] and r['rejected']}=={'SES_OMIT','SES_REPLACE'}
        for c in controls.values())
    report['passed']=report['held']['passed'] and report['bypass']['passed'] and bool(report['observations']) and all(
        item['exit']==0 and (name=='cli' or item['passed']>0 and not item['failed'])
        for side in ('stock','linked') for name,item in report[side].items())


def compare(tree,work,report):
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    source=Path(os.environ['RUST_TREE']).resolve()
    env=dict(os.environ,CARGO_NET_OFFLINE='true',EXACT_SESSION_TEST_PREBUILT='1',TMPDIR=str(target.parent))
    env.pop('RUST_TEST_THREADS',None)
    env.pop('EXACT_VERIFY_TEST_BINARY',None)
    report['browser']=browser(tree)
    def clean(text):
        return text.replace(str(tree),'$ORACLE').replace(str(target),'$TARGET').replace(str(target.parent),'$SCRATCH')
    def command(name,args):
        cmd=['cargo',args[0],'--offline','--locked',*args[1:]]
        print(side,name,' '.join(cmd),flush=True)
        proc=subprocess.run(cmd,cwd=tree,env=env,text=True,capture_output=True)
        logs=target/'selection-runs'
        logs.mkdir(exist_ok=True)
        (logs/(side+'-'+name+'.log')).write_text(proc.stdout+'\n'+proc.stderr)
        data={'command':' '.join(cmd),'exit':proc.returncode}
        if args[0]=='test':
            try:
                data.update(totals(proc.stdout))
            except AssertionError:
                data['unparsed']=True
            data['summaries']=re.findall(r'^test result: .*$',proc.stdout,re.M)
            data['compiled_argument']=re.findall(r'^test (.*compiled_argument_tests::.*?) \.\.\. ok$',proc.stdout,re.M)
        if proc.returncode:
            errors='\n'.join(re.findall(r'\nfailures:\n.*?test result: FAILED[^\n]*',proc.stdout,re.S))
            data['output']=clean(errors or (proc.stdout+proc.stderr)[-6000:])
            print(data['output'][-1500:],flush=True)
        print(name,proc.returncode,data.get('passed'),data.get('failed'),flush=True)
        report[side][name]=data
        (target/'selection-integration.json').write_text(json.dumps(report,indent=2)+'\n')
        if 'could not compile' in proc.stderr or (args[0]=='build' and proc.returncode):
            raise RuntimeError(' '.join(cmd))
    for side in ('stock','linked'):
        report[side]={}
        reset(tree,source)
        if side=='linked':
            install(tree,work)
        for name in ['src/state_tests/compiled_argument_tests.rs','tests/style_selection.rs','tests/held_style_seeds.rs','tests/style_selection/conditional_attribute_selection.rs']:
            assert (tree/'session'/name).read_bytes()==(source/'session'/name).read_bytes()
        trace=target/'selection-calls.log'
        if side=='linked':
            trace.write_text('')
            env['SES_OBSERVE']=str(trace)
        command('compiled',['test','-p','exact-session','--lib','compiled_argument_tests','--','--test-threads=1'])
        if side=='linked':
            env.pop('SES_OBSERVE')
            calls={}
            for row in trace.read_text().splitlines():
                if 'compiled_argument_tests' not in row: continue
                case,name=row.rsplit(' ',1)
                calls.setdefault(case,set()).add(name)
            report['observations']={k:sorted(v) for k,v in calls.items()}
            report['bypass']=bypass(tree,target,env)
        command('dependent',['test','--no-fail-fast','-p','exact-session-host-engine','--','--test-threads=1'])
        command('cli',['build','-p','exact-cli','--bins'])
        command('assigned',['test','--no-fail-fast','-p','exact-session','--test','held_style_seeds','--test','style_selection','--','--include-ignored','--test-threads=1'])
        if side=='linked': report['held']=held(tree,target,env)
        command('session',['test','--no-fail-fast','-p','exact-session','--','--test-threads=1'])
    summarize(report)
    (target/'selection-integration.json').write_text(json.dumps(report,indent=2)+'\n')


if __name__=='__main__':
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    report={}
    compare(target/'pick_rust',target/'selection-library',report)
    if not report['passed']: raise SystemExit(1)
