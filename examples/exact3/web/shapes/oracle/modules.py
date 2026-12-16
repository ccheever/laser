"""The web joiner supplies these same sibling modules in combined builds."""
from pathlib import Path
import shutil


def stage(dest):
    for path in (Path('../types.lsrk'), Path('../shared/plan_view.lsrk'),
                 *Path('../vendor/base/006').glob('*.lsrk')):
        shutil.copy(path, dest)
