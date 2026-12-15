from pathlib import Path as P
import shutil,re,os

package=P('engine/core-engine')
def write(path,data):
    if not path.exists() or path.read_text()!=data:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(data)

def restore(rust,work):
    tree=work/'tree'
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    for p in (P('Cargo.lock'),package/'Cargo.toml',package/'src/viewport.rs'):
        write(tree/p,(rust/p).read_text())
    return tree

def harvest(rust,work,run):
    tree=restore(rust,work)
    tests=tree/package/'tests'
    original=(tests/'layout_env_1245.rs').read_text()
    def function(name):
        start=original.index('fn '+name+'(')
        return original[start:original.index('\n}',start)+2]+'\n'
    entry=original.split('#[test]')[0].replace('use exact_core_engine::CoreEngine;',P('oracle/harvest.rs').read_text())
    entry+=function('duo_poses')+function('mounted')
    count=0
    for name in ['viewport/preferences','layout_env_1245/root_lengths','layout_env_1245/text_size','layout_env_1245/container_units']:
        entry+=f'#[path="{name}.rs"] mod {P(name).name};\n'
        count+=(tests/(name+'.rs')).read_text().count('#[test]')
    write(tests/'ce_capture.rs',entry.replace('include!("transport.rs");',P('oracle/adapter/transport.rs').read_text()))
    trace=work/'capture.tsv'
    trace.unlink(missing_ok=True)
    os.environ['CE_TRACE']=str(trace)
    try:
        log=run('cargo','test','--offline','--locked','-p','exact-core-engine','--features','development','--test','ce_capture','--','--test-threads=1',cwd=tree)
    finally:
        (tests/'ce_capture.rs').unlink()
    cases=set(s.split('\t')[0] for s in trace.read_text().splitlines())
    assert len(cases)==count and f'{count} passed; 0 failed' in log
    return trace.read_text(),sorted(cases)
