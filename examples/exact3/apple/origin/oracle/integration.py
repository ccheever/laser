"""Run intact test sources and identify successful K calls on each test thread."""
import os,re
from pathlib import Path

def trace(work,out):
    # Instrument the generated host binding after it has checked K's status.
    binding=work/'abi/ao.rs'
    observed=work/'observed.rs'
    lines=[]
    for line in binding.read_text().splitlines():
        if line.startswith('pub fn '):
            symbol=line.split('(')[0].split()[-1]
        lines.append(line)
        if line.startswith('pub fn ao_boot('):
            lines.append('#[cfg(test)] if std::env::var_os("AO_SKIP_BOOT").is_some() { return Ok(0) }')
        if 'LaserError::from_status(st)?;' in line:
            lines.append(f'#[cfg(test)] crate::observed("{symbol}");')
    observed.write_text('\n'.join(lines)+'\n')
    lib=out/'src/lib.rs'
    lib.write_text(lib.read_text().replace(str(binding),str(observed))+'''
#[cfg(test)]
fn observed(symbol:&str) {
    use std::io::Write;
    if let Some(path)=std::env::var_os("AO_OBSERVE") {
        let mut log=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        let row=format!("{} {}\\n",std::thread::current().name().unwrap_or("-"),symbol);
        log.write_all(row.as_bytes()).unwrap();
    }
}
''')

def docs(work,args,run,env):
    lib=work/'libexact_apple_origin.rlib'
    main=args.index('-o')
    build=[*args[:main],'-o',lib,*args[main+2:]]
    build[1]='--crate-type=rlib'
    run(build,env=env)
    tail=[a for a in build[main+2:] if not str(a).startswith("-lstatic")]
    result=run(['rustdoc','--test','--edition=2021',work/'overlay/src/lib.rs',
                '--extern','exact_apple_origin='+str(lib),*tail],env=env)
    return int(re.search(r'ok\. (\d+) passed',result).group(1))

def run_matrix(tree, work, run, overlay, report):
    results=report['integration']={}
    cases=[]
    reverse=run(['cargo','tree','--offline','--locked','--workspace','-i','exact-apple-origin','--depth','1'],tree)
    report['dependent_tree']=reverse.replace(str(tree),'$RUST_TREE').splitlines()
    assert len(report['dependent_tree'])==1,'A dependent is available. Add its integration suite.'
    report['rung3']='Unavailable. No dependent in the pinned workspace.'
    matrix=[[],['projected-order','timer'],['notebook-write-stamps'],
            ['startup-probe','timer','notebook-write-stamps']]
    for features in matrix:
        key=','.join(features) or 'default'
        cmd=['cargo','test','--locked','--offline','-p','exact-apple-origin']
        if features: cmd+=['--features',key]
        stock=run(cmd+['--','--test-threads=2'],tree)
        expected=set(re.findall(r'^test (\S+) \.\.\. ok$',stock,re.M))
        assert expected and 'FAILED' not in stock
        extras={} if features else {'attempt.rs':Path('oracle/host.rs').read_text()}
        exe=overlay(tree,features,extras,True)
        log=work/'calls'
        log.write_text('')
        actual=run([exe,'--test-threads=2'],tree,env=dict(os.environ,AO_OBSERVE=str(log)))
        passed=set(re.findall(r'^test (\S+) \.\.\. ok$',actual,re.M))
        assert expected==passed-{'attempt::ao_samples_host'},(expected-passed,passed-expected)
        if not features:
            case='presentation::timer_tests::a_launch_clock_past_the_clock_range_refuses_the_open'
            bypass=run([exe,'--exact',case],tree,env=dict(os.environ,AO_SKIP_BOOT='1'),negative=True)
            assert case+' ... FAILED' in bypass and '1 failed' in bypass
            report['adapter_bypass_refused']=case
        calls={}
        for line in log.read_text().splitlines():
            thread,func=line.rsplit(' ',1)
            calls.setdefault(thread,set()).add(func)
        assert not passed-set(calls), passed-set(calls)
        for name in sorted(passed):
            cases.append('\t'.join([key,name,' '.join(sorted(calls[name]))]))
        results[key]=dict(stock=len(expected),through_adapter=len(passed),with_K_calls=len(passed & set(calls)),
                          stock_doc=sum(map(int,re.findall(r'ok\. (\d+) passed',stock)))-len(expected))
    Path('oracle/cases.tsv').write_text('features\ttest\tobserved_K_calls\n'+'\n'.join(cases)+'\n')
