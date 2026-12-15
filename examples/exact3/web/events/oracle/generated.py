"""Seeded comparisons against Rust. The generated binding can skip one call."""
import os, re, shutil
from pathlib import Path

def generated(root, work, run):
    text=(root/'web/src/events.rs').read_text()
    start=text.index('pub(crate) fn replace_once(')
    (work/'original.rs').write_text(text[start:text.index('\n}',start)+2])
    bindings=(work/'webevents.rs').read_text()
    names=['web_events_replace','web_commands_target','web_commands_path','web_focus_row']
    for name in names:
        pattern=rf'(pub fn {name}\(.*?\) -> Result<i64, LaserError> \{{)'
        bindings,n=re.subn(pattern,rf'\1 if std::env::var("EVENT_SKIP").as_deref()==Ok("{name}") {{return Ok(0)}}',bindings)
        assert n==1
    (work/'guarded.rs').write_text(bindings)
    shutil.copyfile('oracle/generated.rs',work/'generated.rs')
    debug=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    paths=sorted({f.parent for f in debug.glob('build/*/*/out/*.rlib')} | {debug/'deps'})
    serde=next(f for p in paths for f in p.glob('libserde_json-*.rlib'))
    (work/'deps.rsp').write_text(''.join('-Ldependency='+str(p)+'\n' for p in paths))
    run('rustc' ,'--edition=2021','-O',work/'generated.rs','--extern','serde_json='+str(serde),
        '@'+str(work/'deps.rsp'),'-L',work,'-lstatic=webevents','-o',work/'generated')
    os.environ.pop('EVENT_SKIP',None)
    rounds=int(run(work/'generated'))
    assert rounds>=1000000
    for name in names:
        run('env','EVENT_SKIP='+name,work/'generated',fail=True)
    return dict(rounds_per_entry=rounds,bypass_refused=names)
