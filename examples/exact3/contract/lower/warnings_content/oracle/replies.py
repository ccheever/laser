"""Compare the complete public and visitor replies, including exact text and spans."""
from collections import Counter
import os, json
from install import entries

visitors={'op'+str(op) for _,_,op,*_ in entries}
helpers={'cl_warnings_'+name for name in (
    'sound_fits count_plan count_type count_sites count_walk applied names_may_match '
    'split_light_dark same_light_dark dark_accent_fill span_keys style_insert style_lookup style_store style_value').split()}
required=visitors|helpers

def start(work,harvest):
    output=work/('rust-replies.tsv' if harvest else 'k-replies.tsv')
    output.write_text('')
    os.environ['WC_RESULTS']=str(output)

def replies(path):
    return Counter(path.read_text().splitlines())

def verify(work):
    expected=replies(work/'rust-replies.tsv')
    actual=replies(work/'k-replies.tsv')
    assert expected==actual,(list((expected-actual).keys())[:1],list((actual-expected).keys())[:1])
    totals=Counter()
    for line,n in expected.items():
        test,op,errors=line.split('\t',2)
        totals[op]+=n
    assert {'op'+op for op in totals}==visitors|{'op0'}
    assert sum(v for k,v in expected.items() if '::sound_separators\t0\t' in k)==18
    return dict(sorted(totals.items()))

def binary(run,overlay):
    log=run(['cargo','test','--offline','--locked','-p','contract-lower','--lib','--no-run','--message-format=json'],overlay)
    binaries=[r['executable'] for line in log.splitlines() if line.startswith('{')
              for r in [json.loads(line)] if r.get('reason')=='compiler-artifact' and r.get('executable')
              and r['target']['name']=='contract_lower']
    exe,=binaries
    return exe

def drop(run,overlay,work):
    # A Rust answer returned after calling K would mask this change. Require
    # the caller to observe the altered return for every entry independently.
    exe=binary(run,overlay)
    output=work/'drop.tsv'
    trace=work/'drop.trace'
    os.environ.update(WC_RESULTS=str(output),WC_TRACE=str(trace))
    baseline=replies(work/'k-replies.tsv')
    checked=[]
    for name in sorted(required):
        if name in visitors:
            op=name[2:]
            candidates=[s.split('\t')[0] for s in baseline if 'wc_fixtures::' in s and
                        s.split('\t')[1]==op and not s.endswith('\t[]')]
            assert candidates,name
            case=min(candidates,key=lambda t:('scoped_counts' in t,t))
        elif name.startswith('cl_warnings_count_'):
            case='warnings::wc_fixtures::scoped_counts'
        elif name=='cl_warnings_span_keys':
            case='warnings::wc_fixtures::sound_separators'
        elif name.startswith('cl_warnings_style_') or name.endswith('sound_fits'):
            case='warnings::wc_reach::wc_payloads'
        else:
            case='warnings::wc_reach::wc_live_entries'
        expected=Counter({k:n for k,n in baseline.items() if k.startswith(case+'\t')})
        args=[exe,'--exact',case,'--nocapture']
        for bad in [False,True]:
            output.write_text('')
            trace.write_text('')
            path=work/('drop-'+name+'.log')
            import subprocess
            process=subprocess.run(args,cwd=overlay,env=dict(os.environ,WC_DROP=name if bad else ''),
                                   stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
            log=process.stdout
            if bad:path.write_text(log)
            assert name in trace.read_text().splitlines(),(name,case,log[-400:])
            if not bad:
                assert process.returncode==0 and '1 passed' in log and expected==replies(output),(name,case)
            else:
                assert 'discarded '+name in log and (
                    (process.returncode==101 and '1 failed' in log and 'panicked' in log)
                    or (process.returncode==0 and '1 passed' in log and expected!=replies(output))
                ),(name,case,log[-500:])
        checked.append(name)
    print(f"{len(checked)} discarded or altered K replies refused in Cargo tests",flush=True)
    return checked
