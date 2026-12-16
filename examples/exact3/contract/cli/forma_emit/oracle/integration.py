from pathlib import Path
import os, re, shlex, subprocess
import stage,results,parity

command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
def record(report, label, output, code):
    clean=output.replace(str(stage.target.parent),'$SCRATCH')
    recovery,extra=parity.finish_it(output,label)
    counts=results.suite(clean+'\n'+extra)
    counts['initial']=results.suite(clean)['tests']
    counts['recovery']=recovery
    parity.describe(counts,output,extra)
    # The stack overflow can discard the it runner's assertion report.
    icon='forma_icons::a_grouped_row_carries_an_svg_only_icon'
    match=re.search(r'Running tests/it/main\.rs \((.*?)\)',output)
    if icon in counts['failures'] and match:
        binary=stage.tree/match[1]
        cmd=[str(binary), icon, '--exact', '--nocapture']
        result=subprocess.run(cmd,cwd=stage.tree/stage.cli, text=True,
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        counts['isolated']=dict(command=shlex.join([match[1],*cmd[1:]]),exit=result.returncode)
        trace=result.stdout.replace(str(stage.target.parent),'$SCRATCH')
        Path('oracle/'+label+'-icon.txt').write_text(trace.strip()+'\n')
    # Record sampler variability separately. A diagnostic run never
    # overwrites a failure in the original Cargo test inventory.
    cost=re.search(r'Running tests/compile_cost\.rs \((.*?)\)',output)
    if cost:
        args=[cost[1],'compile_cost','--exact','--nocapture']
        samples=[]
        for _ in range(3):
            trial=subprocess.run([str(stage.tree/args[0]),*args[1:]],cwd=stage.tree/stage.cli,
                stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            data=re.search(r'seed=false apps/notes/app.contract: instructions=\[([0-9, ]+)\].*ceiling=(\d+)',trial.stdout)
            if not data:
                assert 'ignored' in trial.stdout and trial.returncode==0,trial.stdout[-600:]
                samples.append(dict(exit=trial.returncode,ignored=True))
                break
            readings=list(map(int,data[1].split(',')))
            samples.append(dict(exit=trial.returncode,readings=readings,minimum=min(readings),ceiling=int(data[2])))
        counts['cost_probe']=dict(command=shlex.join(args),samples=samples)
    dependent=clean.partition('Running unittests src/lib.rs (target/debug/build/exact-agent-mcp/')[2]
    counts['dependent']=results.suite(dependent)['tests']
    counts.update(suite=label,command=shlex.join(command),exit=code)
    report['rungs']['3'].append(counts)
    print(label,counts['tests'],counts['errors'])
    if code or counts['errors'] or counts['aborts'] or counts['tests']['FAILED']:
        report.setdefault('failed_steps',[]).append(label)
    if label=='adapted':
        report['regressions']=parity.compare(*report['rungs']['3'])
        report['integrated']=not bool(report.get('failed_steps') or report['regressions'])
        stock=report['rungs']['3'][0]['failures']
        report['additional_failures']=sorted(set(counts['failures'])-set(stock))
        report['reference_only_failures']=sorted(set(stock)-set(counts['failures']))
    # Keep the first lines of each failing trace. Whole logs stay in scratch.
    recovered=(stage.target.parent/(label+'-recovery.log')).read_text()
    clean+='\n'+recovered.replace(str(stage.target.parent),'$SCRATCH')
    fragments=[]
    for part in re.split('(?m)(?=^---- .* stdout ----$)',clean)[1:]:
        trace=part.split('\n\nfailures:')[0]
        panic=trace.find("thread '")
        if panic>200: trace=trace.splitlines()[0]+'\n...\n'+trace[panic:]
        fragments.append('\n'.join(line.rstrip() for line in trace[:700].rstrip().splitlines()))
    fragments.extend(t for t in clean.splitlines() if 'overflowed its stack' in t or t.startswith('error:'))
    Path('oracle/'+label+'-failures.txt').write_text('\n\n'.join(fragments)+'\n')

def suite(report,label):
    log=stage.target.parent/(label+'.log')
    print(label,shlex.join(command),flush=True)
    with log.open('w') as f:
        result=subprocess.run(command,cwd=stage.tree,stdout=f,stderr=subprocess.STDOUT)
    record(report,label,log.read_text(errors='replace'),result.returncode)
