"""A separate compile-only harness. No simulator access, no modification of Rust tests."""
import json, re, subprocess, sys
from pathlib import Path

def fixture(tests):
    src=Path('oracle/adapter/compile.rs').read_text()
    for filename,stop,subject in [
        ('pull_to_refresh','let sim = create_ephemeral_simulator();','ios_pull_to_refresh_runtime_probe'),
        ('s1_fold_host','let Some(sim) = acquire_duo_or_ios_simulator()', 'fold_host_and_viewport_verify_regions_segments_and_w1_seeds_on_simulator_1245')]:
        raw=(tests/(filename+'.rs')).read_text()
        text=raw[raw.index('use std::fs;'):raw.index(stop)]
        # Retain the same source preparation and all compile assertions.
        if filename=='pull_to_refresh':
            text=text[:text.index('struct EphemeralSimulator')]+text[text.index('fn repo_root()'):]
            text=text[:text.index('fn compile_contract(')]+text[text.index('const REFRESH_HARNESS_SWIFT'):]
            text=text.replace('#[ignore = "requires macOS iOS Simulator runtime"]\n','')
        else:
            text=text[:text.index('struct SimulatorLease')]+text[text.index('fn sim_sdk()'):]
            text=text[:text.index('fn run_on_sim(')]+text[text.index('const FOLD_HOST_HARNESS'):]
        text=text.replace('fn '+subject+'()', 'fn compile_'+filename+'()')
        def forward(m):
            var,op,a,b=m.groups()
            return f'super::lists_patch(&{var}, {a}, {b}, {str(op=="replace").lower()})'
        text,n=re.subn(r'(fold_src|owners|refresh_host_src)\.(replacen?)\(\s*("[^"]*"),\s*("[^"]*")(?:,\s*1)?,?\s*\)',forward,text)
        assert n==3 and text.count('#[test]')==1
        src+='\nmod '+filename+' {\n'+text+'\n}\n}\n'
    return src

def check(work,tree,env,options):
    if sys.platform!='darwin': return dict(skipped='Apple SDK unavailable')
    tests=tree/'apple/tool/tests'
    (tests/'lists_compile.rs').write_text(fixture(tests))
    env=dict(env,LISTS_ARCHIVE=str(work),SWIFT_MAXIMUM_DETERMINISM='1')
    cmd=['cargo','rustc',*options,'--message-format=json','-p','exact-apple-tool','--test','lists_compile',
         '--','-L','native='+str(work),'-l','static=lists']
    p=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
    messages=[json.loads(s) for s in p.stdout.splitlines() if s.startswith('{')]
    report=dict(build=[arg.replace(str(work),'$WORK') for arg in cmd],status=p.returncode)
    if p.returncode:
        errors=''.join(m['message']['rendered'] for m in messages if m.get('reason')=='compiler-message' and m['message']['level']=='error')
        report['output']=(errors+p.stderr[-1500:]).replace(str(tree),'$REFERENCE').replace(str(work),'$WORK')
        print(report['output'][-1600:],flush=True)
        return report
    binary,=[m['executable'] for m in messages if m.get('executable') and m['target']['name']=='lists_compile']
    p=subprocess.run([binary,'--nocapture','--test-threads=1'],cwd=tree/'apple/tool',env=env,capture_output=True,text=True)
    log=p.stdout+p.stderr
    (work/'compile-only.log').write_text(log)
    report.update(status=p.returncode,patch_bytes=[int(n) for n in re.findall('K_PATCH (\\d+)',log)],
                  result=re.findall('test result: .*',log))
    if p.returncode:
        report['output']=log.replace(str(tree),'$REFERENCE').replace(str(work),'$WORK')
    else:
        assert len(report['patch_bytes'])==6 and '2 passed' in log
    print(str(report)[:1100],flush=True)
    return report
