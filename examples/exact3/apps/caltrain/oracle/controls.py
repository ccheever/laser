# Only the scratch bindings used by the integration suite carry this switch.
# The generated kernel, timed build and reference are unchanged.
def controls():
    original=Path(env['K_ABI']).read_text()
    def insert(match):
        name=match[1]
        return match[0]+f'''
    if std::env::var("SKIP_ENTRY").as_deref()==Ok("{name}") {{
        eprintln!("skipping {name}");
        return Ok(Default::default());
    }}
'''
    control=work/'control.rs'
    control.write_text(re.sub(r'(?m)^pub fn ((?:duo|cal|panel)_\w+)\(.*\) -> Result<.*> \{',insert,original))
    env['K_ABI']=str(control)
    env.pop('SKIP_ENTRY',None)
    data['bypass']={}

def reject(entry,exe,*args,cwd=work,artifact=None,expected=None,extra=None):
    if artifact is not None and artifact.exists(): artifact.unlink()
    p=subprocess.run([work/exe,*args],cwd=cwd,env=dict(env,SKIP_ENTRY=entry,**(extra or {})),
                     capture_output=True,text=True,timeout=60)
    out=p.stdout+p.stderr
    assert 'skipping '+entry in out, (entry,out[-500:])
    if expected is None:
        refused=p.returncode!=0 or (artifact is not None and (not artifact.exists() or artifact.read_bytes()!=baseline))
    else:
        refused=(p.returncode,p.stdout,p.stderr.replace('skipping '+entry+'\n',''))!=expected
    assert refused, (entry,'bypass accepted',out[-500:])
    data['bypass'][entry]=[exe,p.returncode]
    print('rejected early return',entry,flush=True)
