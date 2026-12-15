"""Resolve the pinned serde_json with Cargo's artifact stream, on either host."""
from pathlib import Path
import os,json


def build(work,run):
    manifest=Path(os.environ['RUST_TREE'])/'Cargo.toml'
    log=run('cargo','build','--locked','--offline','--manifest-path',manifest,
            '--target-dir',work/'json-target','--release','-p','exact-diag','--lib','--message-format=json')
    dirs=set()
    lib=None
    for line in log.splitlines():
        item=json.loads(line)
        if item.get('reason')!='compiler-artifact': continue
        for file in map(Path,item['filenames']):
            if file.suffix=='.rlib':
                dirs.add(file.parent)
                if item['target']['name']=='serde_json':
                    # Selecting serde_json as the workspace root unifies
                    # preserve_order from unrelated workspace consumers.
                    # The web and diag crates use the sorted map encoding.
                    assert 'preserve_order' not in item['features']
                    lib=file
    assert lib
    deps=[s for path in sorted(dirs) for s in ('-L','dependency='+str(path))]
    run('rustc','--edition=2021','-Cpanic=abort','-O','oracle/generated.rs','--extern','serde_json='+str(lib),
        *deps,'-L',work,'-lstatic=pages','-o',work/'generated')
