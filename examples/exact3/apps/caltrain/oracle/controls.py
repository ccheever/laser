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
    data.setdefault('bypass',{})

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
# Count only successful returns from the actual foreign symbol. The Rust
# projection and the correctness oracle run outside this observation.
def traced_rust(entry, *args, **kwargs):
    original=env['K_ABI']
    source=Path(original).read_text()
    for name in entry.split():
        symbol='let st = unsafe { laser_'+name+'('
        assert source.count(symbol)==1,name
        at=source.index('LaserError::from_status(st)?;',source.index(symbol))
        at=source.index('\n',at)
        source=source[:at]+'\n    crate::K_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);'+source[at:]
    traced=work/'traced.rs'
    traced.write_text(source)
    env['K_ABI']=str(traced)
    try:
        rust(*args,**kwargs)
    finally:
        env['K_ABI']=original

def reject_substitution(exe,case):
    # The equality comparison must succeed before the call-count assertion
    # fails. A panic for any other reason is not evidence of delegation.
    p=subprocess.run([work/exe,'--substitute-rust'],cwd=work,env=env,
                     text=True,capture_output=True,timeout=120)
    assert p.returncode!=0 and 'missing K call: '+case in p.stderr, (case,p.stderr[-1200:])
    data['commands'].append(['./'+exe+' --substitute-rust',p.returncode,'expected missing K call'])
    data['rust_substitution_rejected']=case
    print('rejected Rust substitution',case,flush=True)
