# Collect the build script output in a separate OUT_DIR. The application's
# own Rust binary supplies the CLI errors. Never open a real display.
original_out=env['OUT_DIR']
probe=work/'probe'
probe.mkdir(exist_ok=True)
rust('original_build',src/'build.rs')
env['OUT_DIR']=str(probe)
directive=run(work/'original_build',cwd=src,quiet=True).strip()
env['OUT_DIR']=original_out
assert (probe/'panel.plan').read_bytes()==(Path(original_out)/'panel.plan').read_bytes()
vectors+=f"""pub fn test_panel_directive() -> bool:
	var b: FixedArray[u8, 64]=fixed_new()
	let packed=panel_build(step: 0, ok: true, edit dst: b.as_mut_slice())
	return (packed&255)==1 and base_compare(a: b.as_slice().take(packed>>8), b: {literal(directive.encode())})==0
"""
def cli_failure(exe,args):
    p=subprocess.run([exe,*args],cwd=work,env=env,capture_output=True,text=True)
    assert p.returncode==1 and not p.stdout
    data['commands'].append([' '.join([Path(exe).name,*args]),p.returncode,'expected CLI refusal'])
    return json.loads(p.stderr.split('Error: ',1)[1])
failures={9:['--frame']}
if sys.platform!="linux": failures[10]=[]
messages={}
for code,args in failures.items():
    msg=cli_failure(original_bin,args)
    messages[code]=msg
    arg=args[0] if args else ''
    vectors+=f"""pub fn test_panel_cli_{code}() -> bool:
	var b: FixedArray[u8, 96]=fixed_new()
	let status=panel_main(step: 4, ok: true, arg: {literal(arg.encode())}, file: false, linux_host: false)
	let n=panel_cli_error(code: status, edit dst: b.as_mut_slice())
	return status=={code} and base_compare(a: b.as_slice().take(n), b: {literal(msg.encode())})==0
"""
# On Linux the no-display error is a captured macOS vector. Reuse it
# without launching a live Wayland session or claiming a Linux observation.
if sys.platform=='linux':
    frozen=Path('oracle/vectors.txt').read_text()
    vectors+=frozen[frozen.index('pub fn test_panel_cli_10()'):]
    data['frozen_mac_cli']=1
