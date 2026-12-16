from pathlib import Path
import shutil,os
w=Path(os.environ['CARGO_TARGET_DIR'])/os.environ.get('SEEDS_WORK_NAME','at_seeds')
tree=w/'tree'

def workspace_env():
    # Some workspace crates embed CARGO_MANIFEST_DIR. Reusing their
    # artifacts across two checkouts can mix independent path dependencies.
    return dict(os.environ,CARGO_TARGET_DIR=str(w/'cargo'))

def prepare():
    samples=tree/'apple/tool/examples'
    samples.mkdir(exist_ok=True)
    shutil.copyfile('oracle/harvest.rs',samples/'harvest.rs')
    shutil.copyfile('oracle/adapter/wire.rs',samples/'wire.inc')
    p=samples/'harvest.rs'
    p.write_text(p.read_text().replace('mod wire;', '#[path="wire.inc"] mod wire;'))
