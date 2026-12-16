from pathlib import Path
import os, shutil, subprocess, csv
root=Path.cwd()
rust=Path(os.environ['RUST_TREE']).resolve()
tree=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'reference'
tool=tree/'apple/tool'
tests=tool/'tests'
cargo=['cargo','test','--offline','--locked','-p','exact-apple-tool']
targets=['--test','navigation','--test','navigation_phase','--test','tab_observation']

def stock():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    if not (tree/'.git').exists(): subprocess.run(['git','init','-q'],cwd=tree,check=True)
    for name in ('src/lib.rs','src/selection.rs'):
        orig=rust/'apple/tool'/name
        if orig.read_bytes()!=(tool/name).read_bytes(): shutil.copyfile(orig,tool/name)
    for name in ('src/at_bridge.rs','src/selection/at_views.rs','build.rs'):
        assert not (rust/'apple/tool'/name).exists()
        (tool/name).unlink(missing_ok=True)
    inventory()

def inventory():
    rows=list(csv.DictReader(open('coverage.csv')))
    assert len(rows)==len(set(r['rust_path'] for r in rows))==18
    for row in rows:
        path=row['rust_path']
        data=(rust/path).read_bytes()
        assert (tree/path).read_bytes()==data and len(data.splitlines())==int(row['rust_lines'])

def harvest(run,work):
    def function(name,signature):
        data=(tests/'navigation'/name).read_text()
        start=data.index(signature)
        return data[start:data.index('\n}',start)+2]+'\n'
    helpers=function('field_turn.rs','fn shown_label')+function('inset_work.rs','fn deltas')+function('painted_margins.rs','fn margin_points')
    helpers+='mod backing {\n'+function('painted_backing.rs','pub(super) fn near')+'}\n'
    (tests/'navigation_private.inc').write_text(helpers)
    (tests/'navigation_vectors.rs').write_bytes((tests/'navigation_phase.rs').read_bytes()+b'\n'+Path('oracle/harvest.rs').read_bytes())
    dest=work/'answers.jsonl'
    run(*cargo,'--test','navigation_vectors','--','--exact','harvest_navigation',cwd=tree,env=dict(os.environ,NAV_ROWS=str(dest)))
    return dest.read_bytes()
