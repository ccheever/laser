"""Run from core-plan with RUST_TREE set. This is a known failing comparison."""
from pathlib import Path
import subprocess
import sys
import shutil

sys.path.insert(1, 'oracle')
from adapter.overlay import bridge
from adapter.ownership import approve
from integration import build, WORK

try:
    build()
    source = bridge()
    approve(source)
    (WORK/'adapter').mkdir()
    (WORK/'adapter/index.rs').write_text(source)
    shutil.copyfile(Path('index/oracle/rollback_limit.rs'), WORK/'rollback.rs')
    subprocess.run(['env', f'OUT_DIR={WORK}/loans', 'CP_INDEX_CHECKS=on',
                    'rustc','--edition=2024','--cfg','test','-Adead_code',
                    '-Coverflow-checks=on','-Lnative=loans','-lstatic=cpindex',
                    'rollback.rs','-o','rollback'], cwd=WORK, check=True)
    sys.exit(subprocess.call(['./rollback'], cwd=WORK))
finally:
    shutil.rmtree(WORK)
