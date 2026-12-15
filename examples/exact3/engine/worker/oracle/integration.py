"""Scratch workspace, stock observation and integrated Cargo runs."""
import json
import os
from pathlib import Path
import re
import shutil

from adapter.install import install, restore
from harvest import instrument
import pack
import calls

CARGO = ('cargo','test','--offline','--locked','-p','exact-engine-worker')


def prepare(tree, rust):
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True,
                        ignore=shutil.ignore_patterns('.git','target'))
    restore(tree, rust)
    worker=tree/'engine/worker'
    for name in ('src/bin/burst.rs','src/bin/probe.inc','src/edge.rs','src/audit.rs'):
        (worker/name).unlink(missing_ok=True)
    for name in ['src/tests.rs', *[str(p.relative_to(worker)) for p in (worker/'src/tests').glob('*.rs')]]:
        assert (worker/name).read_bytes()==(rust/'engine/worker'/name).read_bytes()
    tests = (worker / 'src/tests.rs').read_text()
    examples = worker / 'examples'
    examples.mkdir(exist_ok=True)
    (examples / 'probe.inc').write_text(tests[tests.index('struct Probe'):tests.index('struct Harness')])
    probe=(examples/'probe.inc').read_text()
    probe=probe.replace('Vec<Work<u64>> {\n        vec![]', """Vec<Work<u64>> {
        vec![Work { capability: 12, target: String::new(), method: String::new(),
                    url: String::new(), headers: vec![], body: vec![], forced: false,
                    cacheable: false }]""")
    probe=probe.replace('Vec<Ticket> {\n        vec![]', 'Vec<Ticket> {\n        vec![15]')
    (examples/'audit.inc').write_text(probe)
    shutil.copy2('oracle/capacity.rs',examples)
    return tests


def capacity(tree, tests, run):
    sizes = set(map(int, re.findall(r'(?:harness|::start)\(\s*(\d+),', tests)))
    limits = sorted(sizes | {0, 1, 2**32-1, 2**32, 2**32+1, 2**64-1})
    answers = run('cargo','run','--offline','--locked','-p','exact-engine-worker',
                  '--example','capacity','--',*limits,cwd=tree)
    assert answers == Path('oracle/capacity.tsv').read_text()
    return len(answers.splitlines())


def totals(output):
    result = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',output)
    assert result and int(result[0][0])>0
    count = dict(passed=sum(int(p) for p,_ in result),ignored=sum(int(i) for _,i in result))
    print(count,flush=True)
    return count


def appkit(tree, run, *filters):
    messages=run('cargo','rustc','--offline','--locked','-p','exact-engine-worker',
                 '--profile','test','--lib','--message-format=json','--',
                 '--cfg','exact_host_appkit',cwd=tree)
    binary=next(item['executable'] for item in map(json.loads,messages.splitlines())
                if item.get('executable') and item['target']['name']=='exact_engine_worker')
    return totals(run(binary,*filters,cwd=tree/'engine/worker'))


def suites(tree, run, adapter=False):
    result=dict(worker=totals(run(*CARGO,cwd=tree)))
    if adapter and 'EW_CALLS' in os.environ:
        os.environ['EW_CALLS']=str(tree.parent/'worker-calls')
    result['appkit']=appkit(tree,run)
    if adapter and 'EW_CALLS' in os.environ:
        os.environ['EW_CALLS']=str(tree.parent/'dependent-calls')
    result['dependent']=totals(run('cargo','test','--offline','--locked','-p',
                                   'exact-apple-inputs',cwd=tree))
    if adapter and 'EW_CALLS' in os.environ:
        os.environ['EW_CALLS']=str(tree.parent/'worker-calls')
    src=tree/'engine/worker/src'
    lib=src/'lib.rs'
    base=lib.read_text()
    audit=Path('oracle/audit.rs').read_text()
    if adapter:
        audit=audit.replace('.unwrap().next =','.unwrap().queue.words[3] =')
    (src/'audit.rs').write_text(audit)
    try:
        lib.write_text(base+'\n#[cfg(all(test,exact_host_appkit))] mod audit;\n')
        result['boundaries']=appkit(tree,run,'audit::')
    finally:
        lib.write_text(base)
    return result


def observe(tree, work, rust, run, refresh=False):
    trace=work/'observed'
    if trace.exists():
        shutil.rmtree(trace)
    trace.mkdir()
    os.environ['EW_TRACE']=str(trace)
    src=tree/'engine/worker/src'
    shutil.copy2('oracle/edge.rs',src)
    lib=src/'lib.rs'
    lib.write_text(instrument(lib.read_text())+'\n#[cfg(test)] mod edge;\n')
    try:
        cases=totals(run(*CARGO,'--lib',cwd=tree))
        selected=appkit(tree,run,'scroll_coalesce_publishes',
                        'scroll_coalesce_keeps_a_different_batch_together')
        data=pack.traces(trace)
        pack.write(data,work/'observed.json.z')
        names={n.rsplit('-',1)[0] for n in data}
        assert 'appkit_tests_scroll_coalesce_keeps_a_different_batch_together' in names
        if not refresh:
            assert names=={n.rsplit('-',1)[0] for n in pack.load()}
        n=pack.native(data,work,run)
        return dict(default=cases,appkit=selected,workers=len(data),steps=n)
    finally:
        restore(tree,rust)
        del os.environ['EW_TRACE']


def integrated(tree,work,rust,run):
    install(tree,work,rust)
    try:
        result=suites(tree,run,adapter=True)
        src=tree/'engine/worker/src'
        lib=src/'lib.rs'
        base=lib.read_text()
        shutil.copy2('oracle/edge.rs',src)
        lib.write_text(base+'\n#[cfg(test)] mod edge;\n')
        result['additional']=totals(run(*CARGO,'--lib','edge::',cwd=tree))
        # Repeat with counters at the emitted function definitions. An
        # equivalent Rust substitution must fail here, before fault editing.
        os.environ['EW_LIB']=str(calls.build(work,run))
        lib.write_text(base)
        calls.directory(work,'dependent-calls')
        calls.directory(work,'worker-calls')
        calls.directory(work,'default-calls')
        counted=suites(tree,run,adapter=True)
        lib.write_text(base+'\n#[cfg(test)] mod edge;\n')
        counted['additional']=totals(run(*CARGO,'--lib','edge::',cwd=tree))
        assert counted==result, (counted,result)
        seen={name:calls.read(work,name) for name in ('worker-calls','dependent-calls')}
        default=calls.read(work,'default-calls')
        seen['worker-calls']=sorted(set(seen['worker-calls']).union(default))
        print('Emitted K entry points',seen,flush=True)
        assert not calls.missing(seen['worker-calls']), calls.missing(seen['worker-calls'])
        assert {0,18,37,38,40}.issubset(seen['dependent-calls'])
        result['operations']=seen
        result['instrumented']=counted
        calls.directory(work,'equivalent-bypass')
        lib.write_text(calls.same_answers(base))
        bypass=totals(run(*CARGO,'--lib',cwd=tree))
        assert bypass==result['worker']
        ids=calls.read(work,'equivalent-bypass')
        absent=sorted(set(default).difference(ids))
        # Stages 0..4 may not all execute in the default configuration.
        # Every bypassed entry seen in that configuration must disappear.
        bypassed={28,37,38,39,41,*range(32,37)}
        assert {0,18,40,42}.issubset(ids) and not bypassed.intersection(ids)
        assert set(absent)==bypassed.intersection(default) and {28,32,33,37,38,39,41}.issubset(absent)
        result['same_answer_bypass']=dict(worker=bypass,baseline=default,entered=ids,missing=absent)
        print('Equivalent Rust bypass rejected by missing K entries',absent,flush=True)
        del os.environ['EW_CALLS']
        os.environ['EW_LIB']=str(work)
        # A build error cannot count as rejection. Each named test must run
        # and fail when its binding returns immediately without calling K.
        faults=[
            ('ew_empty','k::ew_empty(&mut fields).unwrap()','0u32'),
            ('ew_step','k::ew_step(&mut q.words[..width], &x, &mut y).unwrap()','16u32'),
            ('ew_effect','k::ew_effect(effect, u32::try_from(take[0]).unwrap()).unwrap()','0u32'),
            ('ew_dispatch','k::ew_dispatch(stage, answer).unwrap()','45u32'),
            ('ew_invalid_capacity','k::ew_invalid_capacity(&mut fix).unwrap()','0u32'),
        ]
        for name,expr,stub in faults:
            assert base.count(expr)==1
            lib.write_text(base.replace(expr,stub))
            case='zero_capacity_is_refused_with_its_fix' if name=='ew_invalid_capacity' else 'a_delayed_clock_wakes_for_retry'
            text=run(*CARGO,'--lib',case,cwd=tree,fault=True)
            assert 'test tests::'+case+' ... FAILED' in text
            (work/(name+'.fault.log')).write_text(text)
        result['rejected_adapter_bypasses']=[f[0] for f in faults]
        lib.write_text(base)
        return result
    finally:
        os.environ.pop('EW_CALLS',None)
        os.environ['EW_LIB']=str(work)
        restore(tree,rust)
