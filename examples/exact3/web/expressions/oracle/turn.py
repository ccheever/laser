from pathlib import Path
import os,shutil

def turns(work,run,two,update):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    for name in ['resource.js','finite.js','resource-turn.js']:
        shutil.copyfile(src/name,work/name)
    s=(src/'dataset.rs').read_text()
    (work/'turn_body.rs').write_text(s[s.index('pub(crate) fn guard_resource_turn'):s.index('fn infallible_status_recovery')])
    s=(src/'events.rs').read_text()
    a=s.index('pub(crate) fn replace_once(')
    (work/'events.rs').write_text(s[a:s.index('\n}',a)+2])
    s=(src/"routes.rs").read_text()
    a=s.index("pub(crate) fn select_template(")
    (work/"select.rs").write_text(s[a:s.index("\n}",a)+2])
    shutil.copyfile('oracle/turn.rs',work/'turn.rs')
    run(two,'rustc','--edition=2021',work/'turn.rs','-o',work/'turn')
    rows=run(two,work/'turn')
    path=Path('oracle/turn.tsv')
    if update: path.write_text(rows)
    assert rows==path.read_text()
