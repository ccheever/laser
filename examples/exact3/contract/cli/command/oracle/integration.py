"""Run all suites, isolating each explicit small-stack probe in its own process."""
import json
import os
import re
import sys
from pathlib import Path
sys.path.insert(0,str(Path.cwd().parent/'oracle'))
from group_runner import work, oracle, repo, run, evidence, failures, target, rust, clean


def stack(stage,tree,env):
    source=(rust/'contract/cli/tests/it/stack_depth.rs').read_text()
    cases=re.findall(r'#\[test\](?:\s*#\[[^\n]+\])*\s*fn (\w+)', source)
    assert cases and len(cases)==source.count('#[test]')
    result={}
    for case in cases:
        name='stack_depth::'+case
        text=run(3,stage+'_'+case,['cargo','test','--offline','--locked','-p','contract',
                  '--test','it','--',name,'--exact'],tree,exits=(0,101),**env)
        if 'fatal runtime error: stack overflow' in text:
            result[name]='aborted'
            evidence['rungs']['3'][-1]['error']=clean(text[-680:])
        else:
            verdict=re.search(r'^test '+name+r' \.\.\. (ok|FAILED|ignored)',text,re.M)
            assert verdict, text[-600:]
            result[name]=verdict[1]
    return result


def suites():
    helper = oracle/'stock.py'
    fixtures = target/'..'/'command-fixtures'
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
    evidence['integration_scope'] = {
        'rung_3_met': False,
        'reason': 'Partial CLI overlay. Producer work and dependent library calls still run Rust.',
        'native_ts_pack_set': 'EXACT_TS_TOOLS_DIR' in os.environ,
    }
    suites = {}
    for stage in ['stock','adapted']:
        if stage=='stock':
            run(3,'copy',['python3',helper])
            for module in ('main','build','build/ts','verify'):
                (tree/f'contract/cli/src/{module}.rs').touch()
        else:
            run(3,'install',['python3',oracle/'adapter/install.py'])
            env.update(RUSTC_WRAPPER=oracle/'adapter/compiler.py')
        probes=stack(stage,tree,env)
        text = run(3,stage,['cargo','test','--offline','--locked','--no-fail-fast',
                    '-p','contract','-p','exact-agent-mcp','--','--test-threads=2','--skip','stack_depth::'],
                   tree,exits=(0,101),**env)
        entry = evidence['rungs']['3'][-1]
        entry['stack_depth']=probes
        sections = re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',text,maxsplit=1,flags=re.M)
        assert len(sections)==2, text[-1200:]
        suites[stage] = {}
        for package,log in zip(['contract','exact-agent-mcp'],sections):
            rows = re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)', log, re.M)
            totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
            assert rows and sum(sum(map(int,row)) for row in totals)==len(rows), (package,len(rows),totals)
            if package=='contract': rows+=list(probes.items())
            failed = sorted(k for k,v in rows if v in ('FAILED','aborted'))
            counts = {status:sum(v==status for k,v in rows) for status in ('ok','FAILED','ignored','aborted')}
            assert len(dict(rows))==len(rows), 'ambiguous test names'
            suites[stage][package]=dict(rows)
            entry[package] = dict(counts=counts,failures=failed)
            print(stage,package,counts)
        actual=suites[stage]['contract']
        entry['assigned']={name:actual.get(name) for name in sorted(required)}
        if any(actual.get(name)!='ok' for name in required):
            failures.append('missing or failing assigned test in '+stage)
        if entry['exit']:
            entry['error']=clean(text[-500:])
            if not any(entry[p]['failures'] for p in suites[stage]):
                failures.append('unexplained suite failure '+stage)
    for package,stock in suites['stock'].items():
        adapted=suites['adapted'][package]
        new=sorted(k for k,v in adapted.items() if v in ('aborted','FAILED') and stock.get(k)!=v)
        missing=sorted(k for k,v in stock.items()
                       if k not in adapted or (v!='ignored' and adapted[k]=='ignored'))
        evidence.setdefault('integration_delta',{})[package]=dict(new=new,missing=missing)
        if new or missing:
            failures.append('integration delta '+package)

    from consumer import consumers
    consumers(tree)


if __name__=='__main__':
    try:
        suites()
    finally:
        (work/'suites.json').write_text(json.dumps(evidence,indent=2))
