controls()
adapter=root/'oracle/adapter'
original=(Path(env['OUT_DIR'])/'panel.plan').read_bytes()
env['OUT_DIR']=str(work)
rust('compile_plan',adapter/'build.rs',link=True)
run(work/'compile_plan',cwd=src)
assert original==(work/'panel.plan').read_bytes()
data['plan_bytes']=len(original)
exec(Path('oracle/build_failures.py').read_text())
baseline=original
for entry in ('panel_build','panel_config'):
    reject(entry,'compile_plan',cwd=src,artifact=probe/'panel.plan',extra={'OUT_DIR':str(probe)})
deps='exact_plan exact_linux'
rust('libpanel_monitor.rlib',adapter/'lib.rs',['--crate-name','panel_monitor','--crate-type=rlib'])
libs['panel_monitor']=str(work/'libpanel_monitor.rlib')
deps+=' panel_monitor'
data['rung3']['adapter']=0
for suite in ['flipper','monitor']:
    rust(suite,src/f'tests/{suite}.rs',['--test'],True)
    result=run('./'+suite)
    data['rung3']['adapter']+=int(re.search(r'ok. (\d+) passed',result)[1])
rust('monitor_app',adapter/'main.rs',link=True)
run('./monitor_app','--frame','k.ppm')
run(original_bin,'--frame','rust.ppm')
assert (work/'k.ppm').read_bytes()==(work/'rust.ppm').read_bytes()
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
for entry in ('panel_dimensions','panel_file','panel_read','panel_stats','panel_slot','panel_picture'):
    reject(entry,'monitor','--nocapture','--test-threads=1')
