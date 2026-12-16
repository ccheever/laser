import os, re
from group_runner import work, oracle, repo, run, evidence, failures, target, rust


def suites():
    helper = repo.parent/'oracle/adapter/integrate.py'
    fixtures = target.parent/'command-fixtures'
    fixtures.mkdir(exist_ok=True)
    tree = work/'tree'
    env = dict(CARGO_TARGET_DIR=tree/'target', TMPDIR=fixtures,
               CARGO_NET_OFFLINE='true', COMMAND_WORK=work)
    required = set()
    for module in ('ahead','build_warnings','build_refusals'):
        path = rust/f'contract/cli/tests/it/{module}.rs'
        required.update(module+'::'+case for case in re.findall(r'#\[test\]\s*fn (\w+)',path.read_text()))
    required |= {'build::options_tests::an_entry_takes_an_output_and_no_map',
                 'verify::tests::runs_cargo_from_the_sdk_root_so_the_toolchain_pin_applies'}
    suites = {}
    for stage in ['stock','adapted']:
        if stage=='stock':
            run(3,'copy',['python3',helper,'stock'])
            for module in ('main','build','build/ts','verify'):
                (tree/f'contract/cli/src/{module}.rs').touch()
        else:
            run(3,'install',['python3',oracle/'adapter/install.py'])
            env.update(RUSTC_WRAPPER=oracle/'adapter/compiler.py')
        text = run(3,stage,['cargo','test','--offline','--locked','--no-fail-fast',
                    '-p','contract','-p','exact-agent-mcp','--','--test-threads=2'],
                   tree,exits=(0,101),**env)
        entry = evidence['rungs']['3'][-1]
        sections = re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',text,maxsplit=1,flags=re.M)
        assert len(sections)==2, text[-1200:]
        suites[stage] = {}
        for package,log in zip(['contract','exact-agent-mcp'],sections):
            result = dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)', log, re.M))
            assert result, package
            failed = sorted(k for k,v in result.items() if v=='FAILED')
            counts = {status:list(result.values()).count(status) for status in ('ok','FAILED','ignored')}
            suites[stage][package]=result
            entry[package] = dict(counts=counts,failures=failed)
            print(stage,package,counts)
        actual=suites[stage]['contract']
        entry['assigned']={name:actual.get(name) for name in sorted(required)}
        if any(name not in actual for name in required):
            failures.append('missing assigned test in '+stage)
        if entry['exit'] and not any(entry[p]['failures'] for p in suites[stage]):
            failures.append('unexplained suite failure '+stage)
    for package,stock in suites['stock'].items():
        adapted=suites['adapted'][package]
        new=sorted(k for k,v in adapted.items() if v=='FAILED' and stock.get(k)!='FAILED')
        missing=sorted(stock.keys()-adapted.keys())
        evidence.setdefault('integration_delta',{})[package]=dict(new=new,missing=missing)
        if new or missing:
            failures.append('integration delta '+package)
