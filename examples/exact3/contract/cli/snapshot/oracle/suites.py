"""The CLI and its real MCP dependent share a clean, indexed test root."""
import os
import re
from collections import Counter
from group_runner import evidence, run, repo, work, rust, target, oracle

def suites(modules):
    helper=repo.parent/'oracle/adapter'
    tree=work/'tree'
    fixtures=target.parent/'snapshot-fixtures'
    fixtures.mkdir(exist_ok=True)
    env=dict(TMPDIR=str(fixtures), CARGO_TARGET_DIR=str(tree/'target'), CARGO_PROFILE_TEST_DEBUG='0', CARGO_PROFILE_TEST_OPT_LEVEL='2')
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract',
         '-p','exact-agent-mcp','--','--test-threads=2']
    required=set()
    for path in (rust/'contract/cli/src/snapshot').glob('*.rs'):
        for case in re.findall(r'#\[test\]\s*fn (\w+)\(',path.read_text()):
            required.add(f'snapshot::{path.stem}::{case}')
    results=[]
    for stage in ('stock','adapted'):
        if stage=='stock':
            run(3,'workspace',['python3',helper/'integrate.py','stock','snapshot'])
            for p in [tree/'contract/cli/src/snapshot.rs',*(tree/'contract/cli/src/snapshot').glob('*.rs')]:
                p.touch()
        else:
            run(3,'install',['python3',oracle/'adapter/integrate.py',*modules])
            env.update(CLI_WORK=str(work), RUSTC_WRAPPER=str(oracle/'adapter/compiler.py'),
                       RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib'))
        text=run(3,stage,cmd,cwd=tree,exits=(0,101),**env)
        step=evidence['rungs']['3'][-1]
        parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',text,maxsplit=1,flags=re.M)
        assert len(parts)==2 and 'could not compile' not in text, text[-1000:]
        assert "process didn't exit successfully" not in text and 'fatal runtime error:' not in text, text[-1300:]
        tested=Counter()
        for name,part in zip(('contract','exact-agent-mcp'),parts):
            rows=re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)',part,re.M)
            assert rows and 'test result:' in part
            totals=re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',part,re.M)
            assert totals and len(rows)==sum(sum(map(int,r)) for r in totals),(len(rows),totals)
            tested.update((name,k,v) for k,v in rows)
            step[name]=dict(Counter(v for k,v in rows))
            assert step[name].get('ok',0)>0
        step['snapshot']=len(required & {k for _,k,v in tested if v=='ok'})
        step['failed']=[k for _,k,v in tested if v=='FAILED']
        assert step['snapshot']==len(required)>0
        if step['exit']: assert step['failed'],text[-1200:]
        results.append(tested)
    evidence['integration_delta']={key:sorted(k for (_,k,_),n in diff.items() for _ in range(n))
        for key,diff in [('only_stock',results[0]-results[1]),('only_adapted',results[1]-results[0])]}
    binary=re.search(r'^ +Running unittests src/lib.rs \(([^)]*contract-[^)/]+)\)',parts[0],re.M)
    assert binary
    check_probes(tree/binary[1],required,env)
    for step in evidence['rungs']['3']:
        if step.get('env',{}).get('TMPDIR')==str(fixtures):
            step['env']['TMPDIR']='$CARGO_TARGET_DIR/../snapshot-fixtures'
    assert results[0]==results[1],evidence['integration_delta']

def check_probes(binary,required,env):
    cwd=work/'tree/contract/cli'
    args=[binary,'snapshot::','--test-threads=1']
    output=run(3,'visits',args+['--nocapture'],cwd=cwd,SNAPSHOT_VISITS='1',**env)
    visits=re.findall(r'SNAPSHOT_VISIT (snapshot::\S+) (cli_\w+)',output)
    entries=(work/'probe_names').read_text().splitlines()
    assert set(entries)=={fn for case,fn in visits},(set(entries)-{fn for case,fn in visits})
    step=evidence['rungs']['3'][-1]
    step['calls']=dict(Counter(fn for case,fn in visits))
    step['unreached_tests']=sorted(required-{case for case,fn in visits})
    step['reached_tests']=len(required)-len(step['unreached_tests'])
    assert not step['unreached_tests'],step['unreached_tests']
    def refusals(output):
        return re.findall(r'^test (snapshot::\S+) \.\.\. FAILED$',output,re.M)
    for name in entries:
        for fault in ('skip','replace'):
            output=run(3,fault+'_'+name,args,cwd=cwd,exits=(101,),SNAPSHOT_FAULT=fault+'/'+name,**env)
            refused=refusals(output)
            assert refused and set(refused)<=required,output[-1000:]
            evidence['rungs']['3'][-1]['refused_by']=refused

        # Repeat the same corrupted call, this time discarding it in favor
        # of stock Rust. Its successful tests must fail the refusal gate.
        output=run(3,'rust_'+name,args+['--nocapture'],cwd=cwd,SNAPSHOT_RUST=name,
                   SNAPSHOT_FAULT='replace/'+name,**env)
        markers=re.findall(r'SNAPSHOT_RUST (cli_\w+)',output)
        assert set(markers)=={name} and not refusals(output),output[-1200:]
        assert f'test result: ok. {len(required)} passed; 0 failed;' in output
        evidence['rungs']['3'][-1].update(bypass_calls=len(markers),rejected_by='no failing snapshot test')
