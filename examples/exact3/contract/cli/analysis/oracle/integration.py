"""Compare the complete unmodified Contract and dependent suites by name."""
from collections import Counter, defaultdict
import re
from group_runner import evidence, failures, oracle, repo, run, rust, target, work

helper=repo.parent/'oracle/adapter'
command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
tree=work/'tree'
env={'CARGO_TARGET_DIR':str(tree/'target'),'TMPDIR':str(target/'../tmp')}
trace=work/'calls.tsv'


def names():
    cases={}
    for file in ('collection_checks','collection_port','it/collection_bounds','ported','termination_coverage'):
        src=rust/f'contract/cli/tests/{file}.rs'
        prefix='collection_bounds::' if file.startswith('it/') else ''
        cases[file]=[prefix+n for n in re.findall(r'#\[test\]\s*fn (\w+)\(',src.read_text())]
    cases['unit']=['build_advice::tests::shared_loading_keeps_the_independent_passes_results',
                   'termination::tests::warning_placement_retries_without_attribute_programs']
    return cases


def results(part):
    tests=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',part,re.M)
    counts=dict(Counter(status for _,status in tests))
    counts['failures']=sorted(n for n,s in tests if s=='FAILED')
    counts['aborted']=re.findall(r'^ABORT (\S+)',part,re.M)
    return counts


def binary(output, name):
    pattern=r'^ +Running tests/'+name+r'\.rs \((.+)\)$'
    return (tree/re.search(pattern,output,re.M)[1]).resolve()


def record(output,entry,extra):
    parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',output,maxsplit=1,flags=re.M)
    if len(parts)!=2:
        raise RuntimeError('missing dependent suite')
    entry['original_contract']=results(parts[0])
    entry['contract']=results(parts[0]+'\n'+extra)
    entry['exact-agent-mcp']=results(parts[1])
    entry['stack_overflow']='fatal runtime error: stack overflow' in output
    assert entry['exact-agent-mcp']['ok']>0
    entry['assigned']={}
    passed=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',parts[0]+'\n'+extra,re.M))
    for file,tests in names().items():
        entry['assigned'][file]=dict(cases=len(tests),passed=len(set(tests)&passed),
                                    missing_or_failed=sorted(set(tests)-passed))
    return entry


def suite(name,**options):
    output=run(3,name,command,cwd=tree,exits=(0,101),**env,**options)
    entry=evidence['rungs']['3'][-1]
    extra=''
    if 'fatal runtime error: stack overflow' in output:
        extra=run(3,name+'_recovery',['python3',oracle/'recover.py',binary(output,'it/main'),name+'.log'],**env)
    return record(output,entry,extra)


def attribute(entry):
    calls=defaultdict(Counter)
    for line in trace.read_text().splitlines():
        name,key=line.split('\t')
        calls[name][key]+=1
    counts=Counter()
    missing=[]
    for group,tests in names().items():
        details={test:dict(calls[test]) for test in tests}
        entry['assigned'][group]['calls']=details
        missing.extend(name for name in tests if not calls[name])
    for row in calls.values():
        counts.update(row)
    entry['binding_calls']=dict(counts)
    # Child compiler processes run on their main thread. Isolate these
    # tests with a fresh trace to avoid attributing unrelated requests.
    for i,test in enumerate(missing):
        path=work/f'isolated{i}.tsv'
        path.unlink(missing_ok=True)
        group=next(file for file,tests in names().items() if test in tests)
        stem={'it/collection_bounds':'it/main'}.get(group,group)
        exe=binary((work/'adapted.log').read_text(),stem)
        output=run(3,'isolate_'+str(i),[exe,'--exact',test],cwd=tree/'contract/cli',
                   CLI_ANALYSIS_TRACE=str(path),**env)
        assert '1 passed' in output
        if path.exists():
            entry['assigned'][group]['calls'][test]=dict(Counter(
                line.split('\t')[1] for line in path.read_text().splitlines()))
    entry['unattributed_cases']=[n for item in entry['assigned'].values()
                                 for n,c in item['calls'].items() if not c]
    if not counts or entry['unattributed_cases']:
        failures.append('missing K adapter calls')


def compare(reference,entry):
    for label in ('contract','exact-agent-mcp'):
        before=set(reference[label]['failures']+reference[label]['aborted'])
        after=set(entry[label]['failures']+entry[label]['aborted'])
        entry[label]['added_failures']=sorted(after-before)
        entry[label]['cleared_failures']=sorted(before-after)
        if after-before or entry[label]['ok']+len(after)<reference[label]['ok']+len(before):
            failures.append('regression in '+label)
    attribute(entry)
    print('adapted',entry['contract']['ok'],entry['exact-agent-mcp']['ok'],entry['unattributed_cases'],flush=True)


def integrate(modules):
    run(3,'copy_stock',['python3',helper/'integrate.py','stock'])
    (target.parent/'tmp').mkdir(exist_ok=True)
    reference=suite('stock')
    run(3,'install',['python3',oracle/'adapter/install.py',*modules])
    for path in ['contract/cli/tests','agent/mcp']:
        for src in (rust/path).rglob('*.rs'):
            assert src.read_bytes()==(tree/src.relative_to(rust)).read_bytes()
    trace.unlink(missing_ok=True)
    adapted=suite('adapted',RUSTC_WRAPPER=str(helper/'compiler.py'),CLI_WORK=str(work),
        RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib',
        CLI_ANALYSIS_TRACE=str(trace))
    compare(reference,adapted)


def controls():
    run(2,'build_controls',['rustc','--edition=2024','-O',oracle/'compare.rs',
          '--extern','cli_k=libcli_k.rlib','-Lnative=.','-o','compare'])
    output=run(2,'generated',['./compare'])
    assert output.strip()=='4096 cases per operation, seed 107'
    evidence['rungs']['2'][-1].update(cases=4096,seed=107,operations=5)
    for name in ('views','gather','advice','id','collection','summary'):
        error=run(2,'control_'+name,['./compare',name],exits=(101,))
        assert 'panicked at' in error and name in error
        evidence['rungs']['2'][-1]['refused']=True


def gate():
    """A stock failure is evidence. Only a regression fails comparison."""
    suites = {row['name']: row for row in evidence['rungs']['3']
              if row['name'] in ('stock', 'adapted')}
    assert set(suites) == {'stock', 'adapted'}
    for name, row in suites.items():
        named = any(row[label]['failures'] or row[label]['aborted']
                    for label in ('contract','exact-agent-mcp'))
        if row['exit'] and not named:
            failures.append(name+' unexplained Cargo failure')
        if row['exact-agent-mcp']['failures'] or row['exact-agent-mcp']['aborted']:
            failures.append(name+' dependent tests')
        if row['stack_overflow'] and not row['contract']['aborted']:
            failures.append(name+' unattributed abort')
    for group, before in suites['stock']['assigned'].items():
        after = suites['adapted']['assigned'][group]
        if set(after['missing_or_failed'])-set(before['missing_or_failed']):
            failures.append(group+' added failures')
    evidence['integration_tests_passed'] = all(row['exit']==0 for row in suites.values())
    evidence['comparison_passed'] = not failures
