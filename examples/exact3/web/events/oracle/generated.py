"""Seeded comparisons against Rust. The generated binding can skip one call."""
import os, re, shutil, json
from pathlib import Path

def generated(root, work, run):
    text=(root/'web/src/events.rs').read_text()
    start=text.index('pub(crate) fn replace_once(')
    (work/'original.rs').write_text(text[start:text.index('\n}',start)+2])
    bindings=(work/'webevents.rs').read_text()
    names=['web_events_replace','web_commands_target','web_commands_path','web_focus_row','web_focus_error']
    for name in names+["web_events_policy"]:
        pattern=rf'(pub fn {name}\(.*?\) -> Result<i64, LaserError> \{{)'
        bindings,n=re.subn(pattern,rf'\1 if std::env::var("EVENT_SKIP").as_deref()==Ok("{name}") {{return Ok(0)}}',bindings)
        assert n==1
    (work/'guarded.rs').write_text(bindings)
    shutil.copyfile('oracle/generated.rs',work/'generated.rs')
    # Resolve the actual artifacts with Cargo. Multiple profiles can share the cache.
    messages=run('cargo','test','--locked','--offline','--no-run','-p','exact-static-web',
                 '--lib','--message-format=json',cwd=next((d for d in (work/'reference',work.parent/'reference') if d.is_dir()),root))
    artifacts=[json.loads(line) for line in messages.splitlines() if line.startswith('{')]
    libs=[Path(f) for obj in artifacts if obj['reason']=='compiler-artifact'
          for f in obj['filenames'] if f.endswith('.rlib')]
    paths=sorted({Path(f).parent for obj in artifacts if obj['reason']=='compiler-artifact'
                  for f in obj['filenames']})
    derived={f for obj in artifacts if obj.get('target',{}).get('name')=='serde'
             and 'derive' in obj['features'] for f in obj['filenames']}
    libs.sort(key=lambda f:str(f) not in derived)
    serde=next(f for f in libs if f.name.startswith('libserde_json-'))
    (work/'deps.rsp').write_text(''.join('-Ldependency='+str(p)+'\n' for p in paths))
    run('rustc' ,'--edition=2021','-O',work/'generated.rs','--extern','serde_json='+str(serde),
        '@'+str(work/'deps.rsp'),'-L',work,'-lstatic=webevents','-o',work/'generated')
    os.environ.pop('EVENT_SKIP',None)
    rounds=int(run(work/'generated'))
    assert rounds>=1000000
    for name in names:
        run('env','EVENT_SKIP='+name,work/'generated',fail=True)
    from policies import policies
    return dict(rounds_per_entry=rounds,bypass_refused=names,policies=policies(root,work,run,libs))
