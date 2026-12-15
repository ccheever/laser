from pathlib import Path
import os, re, shlex, subprocess
import stage,results

command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
def record(report, label, output, code):
    clean=output.replace(str(stage.target.parent),'$SCRATCH')
    counts=results.suite(clean)
    dependent=clean.partition('Running unittests src/lib.rs (target/debug/build/exact-agent-mcp/')[2]
    counts['dependent']=results.suite(dependent)['tests']
    counts.update(suite=label,command=shlex.join(command),exit=code)
    report['rungs']['3'].append(counts)
    print(label,counts['tests'],counts['errors'])
    if code:
        report.setdefault('failed_steps',[]).append(label)
    if label=='adapted':
        stock=report['rungs']['3'][0]['failures']
        report['additional_failures']=sorted(set(counts['failures'])-set(stock))
        report['reference_only_failures']=sorted(set(stock)-set(counts['failures']))
    # Keep the first lines of each failing trace. Whole logs stay in scratch.
    fragments=[]
    for part in re.split('(?m)(?=^---- .* stdout ----$)',clean)[1:]:
        fragments.append(part.split('\n\nfailures:')[0][:700].rstrip())
    fragments.extend(t for t in clean.splitlines() if 'overflowed its stack' in t or t.startswith('error:'))
    Path('oracle/'+label+'-failures.txt').write_text('\n\n'.join(fragments)+'\n')

def suite(report,label):
    log=stage.target.parent/(label+'.log')
    print(label,shlex.join(command),flush=True)
    with log.open('w') as f:
        result=subprocess.run(command,cwd=stage.tree,stdout=f,stderr=subprocess.STDOUT)
    record(report,label,log.read_text(errors='replace'),result.returncode)
