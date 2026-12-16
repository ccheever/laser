import json
import fixtures
import join as modules_k
import loads
import bypass
import wasm
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

env = os.environ
root = Path.cwd()
rust = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / 'contract-session'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
env['CARGO_MANIFEST_DIR'] = str(rust / 'contract/cli')
laser = env['LASER']
pin = env['EXACT3_PIN']
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'], exact3_pin=pin,
              rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
              rungs={'1': [], '2': [], '3': []}, failed_steps=[])
modes = sys.argv[1:]
assert modes in ([],['bench'],['--refresh'],['--k-only'],['--differential'])
if modes!=['--k-only']:
    assert report['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()
assert pin in (root/'../PLAN.md').read_text()


def run(rung, name, args, cwd=work, reject=False, pending=None):
    if args[:2]==[laser,'test']:
        args=[*args,'--json']
    cmd = shlex.join(list(map(str,args)))
    cmd = cmd.replace(str(work),'$WORK').replace(laser,'$LASER').replace(str(root),'$SESSION')
    print(name,cmd)
    if pending:
        pending.wait()
        log=(work/'integrated.log').read_text()
        result=subprocess.CompletedProcess(args,pending.returncode,log)
    else:
        result = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        log = result.stdout+result.stderr
        (work/(name+'.log')).write_text(log)
    step = dict(command=cmd,exit=result.returncode,name=name)
    report['rungs'][str(rung)].append(step)
    if m:=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',log):
        step.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    ok = result.returncode == 0
    if args[:2]==[laser,'test']:
        outcome=json.loads(result.stdout)
        assert outcome['test_report_version']==2 and not outcome['entry_errors']
        assert outcome['entries'] and all(e['status']=='complete' for e in outcome['entries'])
        assert [Path(e['path']).name for e in outcome['entries']]==[Path(args[2]).name]
        tests=[t for e in outcome['entries'] for t in e['tests']]
        assert tests and len(tests)==outcome['passed']+outcome['failed']
        assert not outcome['fuel_exhausted']
        step.update(passed=outcome['passed'],total=len(tests),arms=outcome['arms'])
        if reject:
            ok=not ok and not outcome['ok'] and outcome['failed']>0 and any(
                t['status']=='failed' and t['name'].startswith('test_cli_') for t in tests)
            step['refused']=ok
        else:
            ok=ok and outcome['ok'] and all(t['status']=='passed' for t in tests)
    if name=='integrated':
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        step['passed'],step['failed'],step['ignored']=[sum(int(c[i]) for c in counts) for i in range(3)]
        step['suites']=len(counts)
        step['suites_by_target']={}
        for heading,line in re.findall(r'(?:Running |Doc-tests )([^\n]+)\n[\s\S]*?test result: ([^\n]+)',log):
            target_name=heading.split(' (')[0]
            package='exact-agent-mcp' if 'exact-agent-mcp/' in heading or 'exact_agent_mcp' in heading else 'contract'
            step['suites_by_target'][package+' '+target_name]=line.split('; finished')[0]
        step['failures']=re.findall(r'^test (.*?) \.\.\. FAILED$',log,re.M)
        step['aborted']=re.findall(r'^Aborted test (.*?) signal ',log,re.M)
        ok=ok and not step['aborted'] and step['passed']>0 and not step['failed'] and 'tests/incremental_session.rs' in log and 'tests/dev_preflight.rs' in log
    if name=='wasm':
        assert 'overlay row replay passed' in log
        step['overlay_rows']=True
        step['passed']=int(re.search(r'(\d+) wasm replays passed',log)[1])
    if not ok:
        step['error']=log[-1600:].replace(str(work),'$WORK').replace(str(root),'$SESSION')
        report['failed_steps'].append(name)
        raise RuntimeError(log[-2000:])
    print(step)
    return result.stdout


def prepare():
    for path in [root/'../shared.lsrk',root/'overlay_rows.lsrk',root/'../paths/root.lsrk',*(root/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(path,work/path.name)
    published=sorted((root/'../../../base/snapshot').glob('[0-9][0-9][0-9]'))
    for f in (root/'vendor/base').glob('*.lsrk'):
        versions=[d.name for d in published if (d/f.name).is_file() and (d/f.name).read_bytes()==f.read_bytes()]
        print(f.name,versions)
        assert published[-1].name in versions and published[-1].name==(f.parent/'SNAPSHOT').read_text().strip()
    modules_k.stage(root,work)
    return modules_k.join(root,work)

def reference():
    cargo=run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract',
                          '--lib','--message-format=json'],rust)
    artifacts=[json.loads(line) for line in cargo.splitlines()]
    files=[Path(p) for a in artifacts if a['reason']=='compiler-artifact'
           for p in a['filenames'] if p.endswith(('.rlib','.so','.dylib'))]
    deps=[]
    for parent in sorted({p.parent for p in files}):
        deps+=['-L','dependency='+str(parent)]
    for name in ['contract','sha2','contract_syntax','exact_forma','contract_types','contract_lower']:
        lib=next(p for p in files if re.match('lib'+name+r'(-\w+)?\.rlib$',p.name))
        deps+=['--extern',name+'='+str(lib)]
    (work/'deps.args').write_text('\n'.join(deps)+'\n')


def compile_rs(name,*extra):
    run(2,'rustc_'+name,['rustc','--edition=2024','-O','-C','panic=abort',
                          root/'oracle'/(name+'.rs'),'@deps.args','-o',name,*extra])


def vectors(name):
    compile_rs(name)
    result=run(2,name,['./'+name])
    path=root/'oracle'/(name+'_vectors.lsrk')
    if modes==['--refresh']:
        path.write_text(result)
    assert result==path.read_text() and result.count('pub fn test_cli_')>0
    return result


integration=[root/'oracle/adapter/test.sh']
pending=None


def check():
    global pending
    src=prepare()
    (work/'session.lsrk').write_text(src)
    run(1,'verify',[laser,'verify','session.lsrk','--lean'])
    run(1,'build',[laser,'build','session.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libsession.a'])
    if not modes:
        with (work/'integrated.log').open('w') as out:
            pending=subprocess.Popen(integration,cwd=root,stdout=out,stderr=subprocess.STDOUT)
    if modes==['bench']:
        reference()
        compile_rs('bench','-L','.','-lstatic=session')
        print(run(2,'bench',['./bench']),end='')
        run(2,'rustc_meter',['rustc','--edition=2024','-O','-C','panic=abort','--cfg','meter',
                            root/'oracle/bench.rs','@deps.args','-o','meter','-L','.','-lstatic=session'])
        print(run(2,'meter',['./meter']),end='')
        compile_rs('scale','-L','.','-lstatic=session')
        print(run(2,'scale',['./scale']),end='')
        return
    if modes==['--k-only']:
        report['reference']='committed vectors only'
        tests=''.join((root/'oracle'/(name+'_vectors.lsrk')).read_text() for name in ('observe','session'))
    else:
        reference()
        fixtures.extract(rust/'contract/cli',work)
        tests=vectors('observe')+vectors('session')
    tests=(root/'oracle/state.lsrk').read_text()+tests
    for module in ('limits','cache_limits','callbacks','ownership'):
        tests+=(root/'oracle'/(module+'.lsrk')).read_text()
    tests+=(root/'oracle/private.lsrk').read_text()
    replay=work/'replay.lsrk'
    replay.write_text(src+tests)
    run(2,'replay',[laser,'test',replay])
    build,replay_wasm=wasm.commands(replay,root/'oracle/wasm.js')
    run(1,'wasm_build',build)
    run(2,'wasm',replay_wasm)
    # Keep the group library independent of the sibling's stand-in.
    for name in ('root','workspace_policy','missing'):
        shutil.copyfile(root/'../paths'/(name+'.lsrk'),work/(name+'.lsrk'))
    join='from "missing.lsrk" import cli_missing\n'+src+(root/'oracle/path_join.lsrk').read_text()
    (work/'path_join.lsrk').write_text(join)
    run(2,'path_join',[laser,'test','path_join.lsrk'])
    mutations=[
        ('borrowed','a: name, b: canonical)!=0','a: name, b: canonical)==0'),
        ('keys','if answer==1: return cli_cx_output','if answer==2: return cli_cx_output'),
        ('watch','s.edges=used','s.edges=0'),
        ('verify_bytes','b: reused)==0','b: reused)!=0'),
        ('acquire','load.evicted=0','load.evicted=1'),
        ('intern','if live[id]!=0: continue','if live[id]==0: continue'),
        ('sort','a: held, b: paths[start+child])>=0','a: held, b: paths[start+child])<=0'),
        ('lookup','if error==1:', 'if error==2:'),
        ('overlay','entries[b*2+1]=text','entries[b*2+1]=key'),
        ('reuse','parses:, file:, strings:, mapped: mapped==1','parses: true, file:, strings:, mapped: mapped==1'),
        ('checked_root','authored:, expanded:, types:): return false','authored: 0, expanded:, types:): return false'),
        ('checked_borrow','if not ok: return false\n\tcapture=trial','if ok: return false\n\tcapture=trial'),
        ('kept_slot','if writable: return slot','if writable: return CLI_SESSION_NONE'),
        ('stale','req.generation!=reply.generation','req.generation==reply.generation'),
        ('cache','table[old+5]<=table[2]', 'table[old+5]<table[2]'),
    ]
    for name,before,after in mutations:
        peer=work/'session_callbacks.lsrk'
        saved=peer.read_text()
        assert src.count(before)+saved.count(before)==1
        (work/'mutant.lsrk').write_text(src.replace(before,after)+tests)
        try:
            if before in saved: peer.write_text(saved.replace(before,after))
            run(2,'reject_'+name,[laser,'test','mutant.lsrk'],reject=True)
        finally:
            if before in saved: peer.write_text(saved)

    if modes!=['--k-only']:
        loads.compare(root,work,rust,compile_rs,run,report)
        bypass.probe(root,work,compile_rs,run,report)
        compile_rs('generated','-L','.','-lstatic=session')
        summary=run(2,'generated',['./generated'])
        counts=json.loads(summary)
        assert counts['pairs']==[1000000]*9 and counts['entries']==[1000000]*3
        assert counts['accepted']+counts['refused']==1000000
        fields=['path_order_pairs','intern_pairs','overlay_pairs','key_steps','observation_pairs','design_pairs','loan_pairs','replacement_pairs','file_pairs']
        report['rungs']['2'][-1].update(zip(fields,counts['pairs']))
        report['rungs']['2'][-1].update(entries=len(counts['entries']),entry_counts=counts['entries'],
            accepted_per_entry=counts['accepted'],refused_per_entry=counts['refused'])
    if not modes:
        run(3,'integrated',integration,root,pending=pending)


try:
    check()
except Exception as e:
    if not report['failed_steps']:
        report['failed_steps'].append(str(e)[:500] or 'assertion')
    raise
finally:
    if pending is not None and pending.returncode is None:
        pending.wait()
    if modes not in (['bench'],['--k-only']):
        destination = root/'evidence.json' if not modes else work/'differential.json'
        destination.write_text(json.dumps(report,indent=2)+'\n')
