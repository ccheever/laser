"""Build the experimental adapter only in a private copy of the pinned workspace."""
from pathlib import Path
import shutil, os

root = Path(os.environ['LANE_ROOT'])
dst = root/'scratch/integrated'
if not dst.exists():
    shutil.copytree(root/'rust', dst, symlinks=True)
src = root/'rust/js/value/src'
here = dst/'js/value/src'
shutil.copy(root/'scratch/value.rs', here/'k.rs')
shutil.copy('oracle/plan.rs', here/'table.rs')
(here/'lib.rs').write_text((src/'lib.rs').read_text()+'\n#[allow(unused)] mod k;\nmod table;\n')
tests = (src/'declared.rs').read_text()
(here/'declared.rs').write_text(Path('oracle/adapter/declared.rs').read_text() +
                                '\n' + tests[tests.index('#[cfg(test)]'):])
