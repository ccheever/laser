import os, shutil
from pathlib import Path as P

pkg=P("engine/core-engine")
def write(path,text):
    if not path.exists() or path.read_text()!=text:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(text)

def reset(rust,work):
    tree=work/'tree'
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    for path in [P('Cargo.lock'),P('contract/cli/src/map.rs'),P('contract/cli/Cargo.toml'),pkg/'Cargo.toml',pkg/'src/development/mod.rs',pkg/'src/canonical.rs',pkg/'src/lib.rs',pkg/'src/terminal_reload.rs',pkg/'src/style_snapshot/mod.rs']:
        write(tree/path,(rust/path).read_text())
    return tree

def capture(tree,work,run):
    # The extra integration target calls only the public surface. Keep every
    # original assertion and add observations at the same four boundaries.
    src=(tree/pkg/'src/development/tests.rs').read_text()
    assert src.count('\n}')==src.count('#[test]')
    text=src.replace('\n}', '\n    inspect_after(&mut engine);\n}')
    text=text.replace('use super::*;',P('oracle/harvest.rs').read_text())
    extra=work/'ownership.tsv'
    extra.unlink(missing_ok=True)
    os.environ['INSPECT_EXTRA']=str(extra)
    for marker,phase in [('    engine.open("/").unwrap();','new'),('    let Answered::Node','opened'),
                         ('    assert_eq!(engine.run(), Verdict::Accepted);','queued')]:
        assert text.count(marker)==src.count('#[test]')
        text=text.replace(marker,'    sample(&engine, "'+phase+'");\n'+marker)
    text=text.replace(marker,marker+'\n    sample(&engine, "ran");')
    probe=tree/pkg/'tests/inspect_capture.rs'
    write(probe,text)
    trace=work/'trace.tsv'
    trace.unlink(missing_ok=True)
    os.environ['INSPECT_TRACE']=str(trace)
    try:
        log=run('cargo','test','--offline','--locked','-p','exact-core-engine','--features','state-schema',
                '--test','inspect_capture','--','--test-threads=1',cwd=tree)
        assert f"{src.count('#[test]')} passed; 0 failed" in log
    finally:
        probe.unlink()
    return trace.read_text()
