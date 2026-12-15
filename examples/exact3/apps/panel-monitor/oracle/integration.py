controls()
adapter=root/'oracle/adapter'
original=(Path(env['OUT_DIR'])/'panel.plan').read_bytes()
env['OUT_DIR']=str(work)
rust('compile_plan',adapter/'build.rs',link=True)
run(work/'compile_plan',cwd=src)
assert original==(work/'panel.plan').read_bytes()
data['plan_bytes']=len(original)
exec(Path('oracle/build_failures.py').read_text())
for entry,output in [('panel_build','panel.plan'),('panel_config','keys.rs')]:
    baseline=(work/output).read_bytes()
    reject(entry,'compile_plan',cwd=src,artifact=probe/output,extra={'OUT_DIR':str(probe)})
exec(Path('oracle/fixtures.py').read_text())
deps='exact_plan exact_linux'
rust('libpanel_monitor.rlib',adapter/'lib.rs',['--crate-name','panel_monitor','--crate-type=rlib'])
# Compare complete CLI frames with identical readings on both hosts.
# Keep the live-root invocation below as a separate process test.
deps+=' panel_monitor'
def fixture_main(name, path, root_expr, link):
    source=path.read_text()
    assert source.count(root_expr)==1
    machine='root: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/machine"),'
    (work/(name+'.rs')).write_text(source.replace(root_expr,machine))
    rust(name,name+'.rs',link=link)
    run('./'+name,'--frame',name+'.ppm')
    return (work/(name+'.ppm')).read_bytes()

fixed=fixture_main('rust_fixed',src/'src/main.rs','root: "/".into(),',False)
libs['panel_monitor']=str(work/'libpanel_monitor.rlib')
assert fixed==fixture_main('k_fixed',adapter/'main.rs','root: route.clone().into(),',True)
data['fixture_frame_sha256']=hashlib.sha256(fixed).hexdigest()
data['rung3']['adapter']=0
for suite in ['flipper','monitor']:
    rust(suite,src/f'tests/{suite}.rs',['--test'],True)
    result=run('./'+suite)
    data['rung3']['adapter']+=int(re.search(r'ok. (\d+) passed',result)[1])
assert data["rung3"]["adapter"]==data["rust_tests"]
rust('monitor_app',adapter/'main.rs',link=True)
run('./monitor_app','--frame','k.ppm')
run(original_bin,'--frame','rust.ppm')
live=[(work/f).read_bytes() for f in ('k.ppm','rust.ppm')]
for frame in live:
    assert len(frame)==len(fixed) and frame.split(b'\n',3)[:3]==fixed.split(b'\n',3)[:3]
# Linux /proc can change between reads. The fixed comparison checks every pixel.
if sys.platform!='linux': assert live[0]==live[1]
data['live_frames_equal']=live[0]==live[1]
data['frame_bytes']=(work/'k.ppm').stat().st_size
for code,args in failures.items():
    assert cli_failure('./monitor_app',args)==messages[code]
data['cli_refusals']=len(failures)
# Include the platform error from writing to a directory.
args=['--frame','.']
message=cli_failure(original_bin,args)
assert cli_failure('./monitor_app',args)==message
data['cli_refusals']+=1
reject('panel_main','monitor_app','--frame','omitted.ppm',artifact=work/'omitted.ppm')
for entry,args in [('panel_cli_error',['--frame']),('panel_main_text',['--frame','.'])]:
    reference=subprocess.run([original_bin,*args],cwd=work,capture_output=True,text=True,env=env)
    reject(entry,'monitor_app',*args,expected=(reference.returncode,reference.stdout,reference.stderr))
