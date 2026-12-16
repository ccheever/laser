"""Compare the same Cargo tests before and after the scratch overlay."""
import os
import re
import shutil
from pathlib import Path
from group_runner import run, evidence, failures, work, rust, oracle, target, clean

def summarize(output):
    totals=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',output,re.M)
    return dict(zip(('passed','failed','ignored'),(sum(map(int,col)) for col in zip(*totals))))

def integrate(ready=None):
    tree=target/'manifest-suite'
    fixtures=target/'manifest-fixtures'
    fixtures.mkdir(exist_ok=True)
    env=dict(TMPDIR=str(fixtures),CARGO_TARGET_DIR=str(tree/'target'),MF_WORK=str(work))
    if tree.exists():
        assert (tree/'.mf-copy').exists()
        for path in tree.iterdir():
            if path.name in ('target','.mf-copy'):continue
            if path.is_symlink() or path.is_file():path.unlink()
            else:shutil.rmtree(path)
    shutil.copytree(rust,tree,symlinks=True,dirs_exist_ok=True,
                    ignore=lambda p,names:['target','.git'] if Path(p)==rust else [])
    (tree/'.mf-copy').touch()
    run(3,'index_init',['git','init','-q'],cwd=tree)
    run(3,'index_files',['git','add','-f','.',':!target',':!.mf-copy'],cwd=tree)
    # Force Cargo to rebuild the original bodies after a previous overlay.
    (tree/'contract/cli/src/manifest.rs').touch()
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    outcomes={}
    tested={}
    for name in ['stock','adapter']:
        if name=='adapter':
            if ready: ready()
            run(3,'install',['python3',oracle/'adapter/install.py'],cwd=tree,**env)
            env.update(RUSTC_WRAPPER=str(oracle/'adapter/compiler.py'),RUSTDOCFLAGS='-L dependency='+str(work)+' --extern manifest_k='+str(work/'libmanifest_k.rlib'))
        output=run(3,name,cmd,cwd=tree,exits=(0,101),**env)
        record=evidence['rungs']['3'][-1]
        parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',output,maxsplit=1,flags=re.M)
        assert len(parts)==2, output[-1000:]
        record['contract'],record['exact-agent-mcp']=map(summarize,parts)
        assert record['contract']['passed']>0 and record['exact-agent-mcp']['passed']>0
        record['failures']=sorted(re.findall(r'^test (.*?) \.\.\. FAILED$',output,re.M))
        record['focused']=sorted(re.findall(r'^test ((?:manifest|declared_source)::.*?) \.\.\. ok$',output,re.M))
        assert sum(x.startswith('declared_source::') for x in record['focused'])==4
        tested[name]=sorted(re.findall(r'^test (.*?) \.\.\. (?:ok|FAILED|ignored).*$',output,re.M))
        assert len(tested[name])==sum(record['contract'].values())+sum(record['exact-agent-mcp'].values())
        assert len(record['failures'])==record['contract']['failed']+record['exact-agent-mcp']['failed']
        outcomes[name]=record
        print(name,record['contract'],record['exact-agent-mcp'])
    delta=sorted(set(outcomes['adapter']['failures'])-set(outcomes['stock']['failures']))
    evidence['new_failures']=delta
    if delta or outcomes['adapter']['focused']!=outcomes['stock']['focused']:
        failures.append('integration delta')
    evidence['stock_only_failures']=sorted(set(outcomes['stock']['failures'])-set(outcomes['adapter']['failures']))
    if tested['adapter']!=tested['stock']:
        failures.append('integration test list changed')
    for name, result in outcomes.items():
        if result['exit'] and not result['failures']:
            failures.append(name+' exited without named test failures')
        if result['exact-agent-mcp']['failed']:
            failures.append(name+' dependent tests failed')
        if any(t.startswith(('manifest::','declared_source::')) for t in result['failures']):
            failures.append(name+' manifest or declared-source test failed')
    summarize_failures()
    controls(tree, env)


def controls(tree, env):
    import json
    run(3,'control_install',['python3',oracle/'adapter/control.py'],cwd=tree,**env)
    names=json.loads((work/'control-list.json').read_text())
    output=run(3,'control_build',['cargo','test','--offline','--locked','-p','contract','--lib',
                                   '--no-run','--message-format=json'],cwd=tree,**env)
    executables=[entry['executable'] for line in output.splitlines() if line.startswith('{')
                 for entry in [json.loads(line)] if entry.get('executable')]
    assert len(executables)==1
    args=[executables[0],'--exact','manifest::cli_manifest_response_dependency']
    rejected=[]
    for name in names:
        for bypass in [False,True]:
            step=('bypass_' if bypass else 'use_')+name
            result=run(3,step,args,cwd=tree,exits=(101,) if bypass else (0,),
                       TMPDIR=env['TMPDIR'],MF_PROBE=name,MF_BYPASS=name if bypass else '')
            if bypass:
                assert 'K response discarded by '+name in result
                rejected.append(name)
            else:
                assert '1 passed' in result
    assert len(rejected)==len(names)>0
    evidence['adapter_controls']=dict(entries=len(names),rejected=rejected)


def summarize_failures():
    """Preserve the failing target summaries and first diagnostic per test."""
    from group_runner import repo
    lines=[]
    for name in ('stock','adapter'):
        text=(work/(name+'.log')).read_text(errors='replace')
        lines.extend([name, *re.findall(r'^test result: FAILED.*$',text,re.M)])
        for section in re.split(r'^---- ',text,flags=re.M)[1:]:
            title,_,body=section.partition(' stdout ----')
            if not body:continue
            summary=[line for line in body.splitlines() if line.strip()][:2]
            lines.append(title)
            for raw in summary:
                raw=re.sub(r'\(\d{4,}\) panicked','panicked',clean(raw))
                lines.append('  '+(raw if len(raw)<400 else raw[:397]+'...').rstrip())
        lines.extend([*re.findall(r'^error: .*targets? failed.*(?:\n    .*)*',text,re.M),''])
    (repo/'suite-failures.txt').write_text('\n'.join(lines))
