"""Require a missing call and an ignored native result to fail at every entry."""
from pathlib import Path
import re, shutil, os, subprocess

def reject_skips(work,run):
    probes=Path('oracle/skip.rs').read_text()
    # Each one-line comparison names its Rust expected value after '=>'.
    answers=dict(re.findall(r'^\s*probe!\((ses_origin_\w+)\(.*\) => (.*)\);$',probes,re.M))
    names=[]
    def inject(match):
        name,kind=match[1],match[2]
        names.append(name)
        # Perturb a successful native response immediately after the FFI.
        # The adapter still has to consume and return it to its caller.
        delta={'bool':'out_ret = !out_ret','SesRequest':'out_ret.op ^= 1',
               'SesOriginHost':'out_ret.variant ^= 1','SesOriginRead':'out_ret.tag ^= 1',
               'SesOriginObserver':'out_ret.action ^= 1'}.get(kind,'out_ret ^= 1')
        start=match[0].index('\n')
        before=match[0][:start]+f'''
    if std::env::var("SKIP").as_deref()==Ok("{name}") {{
        eprintln!("skipped {name}");
        return Ok(Default::default());
    }}'''
        return before+match[0][start:]+f'''
    if std::env::var("CHALLENGE").as_deref()==Ok("{name}") {{
        eprintln!("challenged {name}");
        {delta};
    }}
    #[cfg(substitute="{name}")]
    let out_ret: {kind} = {answers[name]};'''
    s=(work/'origin.rs').read_text()
    changed=re.sub(r'pub fn (ses_origin_\w+)\([^\n]*?\) -> Result<(\w+), LaserError> \{\n.*?LaserError::from_status\(st\)\?;',inject,s,flags=re.S)
    assert names and len(names)==s.count('pub fn ses_origin_') and set(names)==set(answers)
    (work/'skip_bindings.rs').write_text(changed)
    shutil.copy('oracle/skip.rs',work)
    args=['rustc','--edition=2021','-Awarnings','skip.rs','-L.','-lstatic=origin']
    run(*args)
    run('./skip')
    def exercise(binary,variable,name):
        r=subprocess.run([binary],env=dict(os.environ,**{variable:name}),cwd=work,capture_output=True,text=True)
        marker='challenged ' if variable=='CHALLENGE' else 'skipped '
        assert marker+name in r.stderr,(name,r.stderr)
        if r.returncode: assert 'assertion' in r.stderr,r.stderr
        return r.returncode!=0
    failed=[]
    for name in names:
        assert exercise('./skip','SKIP',name),name
        assert exercise('./skip','CHALLENGE',name),name
        run(*args,'--cfg',f'substitute="{name}"','-o','shadow')
        run('./shadow')
        # Substituting the correct Rust value hides the corrupted response.
        # An unchanged successful comparison must fail this sensitivity gate.
        if not exercise('./shadow','CHALLENGE',name): failed.append(name)
    assert failed==names
    return dict(entries=names,skipped=len(names),substitutions_refused=len(failed))
