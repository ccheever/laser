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

def check(work,tree,env,options,captures):
    if sys.platform!='darwin': return dict(skipped='Apple SDK unavailable')
    tests=tree/'apple/tool/tests'
    (tests/'lists_compile.rs').write_text(fixture(tests)+companion(tests))
    env=dict(env,LISTS_ARCHIVE=str(work),SWIFT_MAXIMUM_DETERMINISM='1')
    cmd=['cargo','rustc',*options,'--message-format=json','-p','exact-apple-tool','--test','lists_compile',
         '--','-L','native='+str(work),'-l','static=lists']
    p=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
    messages=[json.loads(s) for s in p.stdout.splitlines() if s.startswith('{')]
    report=dict(build=[arg.replace(str(work),'$WORK') for arg in cmd],status=p.returncode)
    if p.returncode:
        errors=''.join(m['message']['rendered'] for m in messages if m.get('reason')=='compiler-message' and m['message']['level']=='error')
        report['output']=(errors+p.stderr[-1500:]).replace(str(tree.resolve()),'$REFERENCE').replace(str(tree),'$REFERENCE').replace(str(work),'$WORK')
        print(report['output'][-1600:],flush=True)
        return report
    binary,=[m['executable'] for m in messages if m.get('executable') and m['target']['name']=='lists_compile']
    p=subprocess.run([binary,'--nocapture','--test-threads=1'],cwd=tree/'apple/tool',env=env,capture_output=True,text=True)
    log=p.stdout+p.stderr
    (work/'compile-only.log').write_text(log)
    report.update(status=p.returncode,patch_bytes=[int(n) for n in re.findall('K_PATCH (\\d+)',log)],
                  result=re.findall('test result: .*',log))
    widths=[int(n) for n in re.findall(r'K_WIDTH (\d+)',log)]
    checks=[x=='true' for x in re.findall('K_CHROME (true|false)',log)]
    report.update(widths=widths,chrome=checks)
    if p.returncode:
        report['output']=log.replace(str(tree.resolve()),'$REFERENCE').replace(str(tree),'$REFERENCE').replace(str(work),'$WORK')
    else:
        assert len(report['patch_bytes'])==6 and '3 passed' in log
        assert widths==[r[-1] for r in captures if r[0]=='width']
        assert checks==[r[3] for r in captures if r[0]=='chrome']
    print(str(report)[:1100],flush=True)
    return report

def companion(tests):
    # Keep every stimulus, engine call, assertion and failure message.
    engine=contract_experiment((tests/'nested_paging/engine.rs').read_text())
    expr='(text.len() as f32 * size * 0.5).min(width)'
    compare='if retained == rebuilt {'
    assert engine.count(expr)==engine.count(compare)==1
    engine=engine.replace(expr,'''{
                let bits=super::lists::at_lists_width(text.len().try_into().unwrap(),
                    size.to_bits(),width.to_bits(),std::hint::black_box(0.0f32).min(-0.0).is_sign_negative()).unwrap();
                println!("K_WIDTH {bits}");
                f32::from_bits(bits)
            }''')
    engine=engine.replace(compare,'''let same=super::lists::at_lists_chrome(retained as u64, rebuilt as u64).unwrap();
        println!("K_CHROME {same}");
        if same {''')
    return 'use exact_apple_tool::root;\nmod engine {\n'+engine+'\n}\n'

def contract_experiment(engine):
    # Additional input to the engine, separate from both runs of the
    # original failing compile_path test. Use the selection test's plan.
    old='contract::compile_path(&super::root().join("apple/tool/tests/nested_paging/app.contract"))'
    assert engine.count(old)==1
    return engine.replace(old,'contract::compile(include_str!("nested_paging/app.contract"))')
