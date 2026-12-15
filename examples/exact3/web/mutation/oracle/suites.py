from adapter.patch import prepare
from pathlib import Path
import os,re,subprocess, json,sys

def offline(cmd):
    if sys.platform=='darwin':
        cmd=['sandbox-exec','-p','(version 1)(allow default)(deny network-outbound)(deny network-inbound)']+cmd
    elif sys.platform.startswith('linux'):
        cmd=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())]+cmd
    return cmd

def totals(output):
    # Some tests print the complete stdout of nested libtest invocations.
    # Only the last result per Cargo target counts in the enclosing suite.
    result=dict(passed=0,failed=0,ignored=0,failures=[])
    for group in re.split(r'(?m)^     Running |^   Doc-tests ',output):
        summaries=re.findall(r'(?m)^test result: [^\n]*?(\d+) passed; (\d+) failed; (\d+) ignored;',group)
        if not summaries: continue
        for key,value in zip(('passed','failed','ignored'),summaries[-1]):
            result[key]+=int(value)
        if int(summaries[-1][1]):
            failures=group.rsplit('\nfailures:\n',1)[-1].split('\ntest result:',1)[0]
            result['failures']+=re.findall(r'(?m)^    (\S+)$',failures)
    result['failures'].sort()
    return result

def suites(work,ref,run,full=False,prepared=False):
    label='reference' if ref else 'linked'
    tree=work/'workspace' if prepared else prepare(work,ref,run)
    (tree/'target').mkdir(exist_ok=True)
    trace=work/'capture.jsonl'
    env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    if ref:
        trace.write_text('')
        env['MUTATION_TRACE']=str(trace)
    elif not full:
        trace=work/'calls.tsv'
        trace.write_text('')
        env['MUTATION_CALLS']=str(trace)
    tests=[('templates',['-p','exact-static-web','--lib','--','mutation::']),
           ('saves',['-p','exact-static-web','--test','collection','--test','saves'])]
    if full:
        tests=[('dependent',['-p','exact-web-routes-check']),('web',['-p','exact-static-web'])]
    results={}
    for key,opts in tests:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast']+opts
        if full: cmd=offline(cmd)
        log=work/(label+'-'+key+'.log')
        print(' '.join(cmd),flush=True)
        with log.open('w') as out:
            rc=subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT).returncode
        output=log.read_text()
        counts=totals(output)
        results[key]=dict(counts,exit=rc,command=' '.join(cmd))
        print(key,results[key],flush=True)
        if rc or not counts['passed']:
            print(output[-2000:],flush=True)
            if 'error[E' in output: break
    (work/(label+('-full' if full else '')+'.json')).write_text(json.dumps(results))
    return results

if __name__=='__main__':
    data=suites(Path(os.environ['TMPDIR']),sys.argv[1]=='reference',lambda *a:subprocess.run(a,check=True),sys.argv[1]=='full')
    sys.exit(int(any(r['exit'] or not r['passed'] for r in data.values())))

def hourly(work,stock=False):
    """The ignored engine product is the slow publication test in this group."""
    cmd=['cargo','test','--offline','--locked','-p','exact-static-web','--test','saves',
         '--','--ignored','--exact','saves_hourly_engine_product','--nocapture']
    print(' '.join(cmd),flush=True)
    label='stock-hourly' if stock else 'hourly'
    trace=work/(label+'-calls.tsv')
    trace.write_text('')
    log=work/(label+'.log')
    with log.open('w') as out:
        rc=subprocess.run(offline(cmd),cwd=work/('stock' if stock else 'workspace'),env=dict(os.environ,
            MUTATION_CALLS=str(trace),NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"'),
            stdout=out,stderr=subprocess.STDOUT).returncode
    from collections import Counter
    calls=Counter(line.split('\t')[1] for line in trace.read_text().splitlines())
    result=dict(totals(log.read_text()),exit=rc,command=' '.join(cmd),calls=calls)
    (work/(label+'.json')).write_text(json.dumps(result))
    return result

def mode_repeats(work):
    """Retest a linked-only failure on the same binary before switching trees."""
    log=(work/'linked-web.log').read_text()
    binary=Path(re.search(r'(?m)^     Running tests/mode_pins.rs \((.+)\)$',log)[1])
    name='window::window_mode_names_tokens_with_incompatible_shapes'
    cmd=[str(binary),'--exact',name]
    trials=[]
    for i in range(5):
        proc=subprocess.run(offline(cmd),cwd=work/'workspace/web',text=True,
            env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"'),
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/f'mode-repeat-{i}.log').write_text(proc.stdout)
        trial=totals(proc.stdout)
        assert trial['passed']+trial['failed']==1
        trials.append(dict(trial,exit=proc.returncode))
    return dict(case=name,trials=trials)
