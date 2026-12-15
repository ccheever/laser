# Use the same cwd and OUT_DIR on both sides, including a write to a
# non-directory. Only the rustc panic location differs.
def panic(exe, cwd, directory):
    process_env=dict(env,RUST_BACKTRACE='0')
    if directory is None: process_env.pop('OUT_DIR')
    else: process_env['OUT_DIR']=str(directory)
    p=subprocess.run([work/exe],cwd=cwd,env=process_env,capture_output=True,text=True)
    assert p.returncode and 'panicked at ' in p.stderr, p
    return p.returncode,p.stdout,p.stderr.split('panicked at ',1)[1].split('\n',1)[1].split('\nnote:',1)[0].strip()

bad=work/'bad'
bad.mkdir(exist_ok=True)
(bad/'panel.contract').write_text('not a contract')
data['build_refusals']={}
for kind,cwd,directory in [('compile',bad,probe),('environment',src,None),('write',src,work/'app.rs')]:
    original_panic=panic('original_build',cwd,directory)
    actual=panic('compile_plan',cwd,directory)
    assert actual==original_panic,(actual,original_panic)
    data['build_refusals'][kind]=actual[0]
