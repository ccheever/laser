import re, shutil, os, subprocess

def reject_skips(work,run):
    names=[]
    def inject(match):
        names.append(match[1])
        return match[0]+f'''
    if std::env::var("SKIP").as_deref()==Ok("{match[1]}") {{
        eprintln!("skipped {match[1]}");
        return Ok(Default::default());
    }}
'''
    s=(work/'origin.rs').read_text()
    changed=re.sub(r'pub fn (ses_origin_\w+)\([^\n]*?\) -> Result<\w+, LaserError> \{',inject,s)
    assert names and len(names)==s.count('pub fn ses_origin_')
    (work/'skip_bindings.rs').write_text(changed)
    shutil.copy('oracle/skip.rs',work)
    run('rustc','--edition=2021','-Awarnings','skip.rs','-L.','-lstatic=origin')
    run('./skip')
    for name in names:
        r=subprocess.run(['./skip'],env=dict(os.environ,SKIP=name),cwd=work,capture_output=True,text=True)
        assert r.returncode!=0 and 'skipped '+name in r.stderr,(name,r.stderr)
    return names
