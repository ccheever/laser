"""Stage only the published lowerer operations needed by this reader."""
from pathlib import Path
import shutil

def stage(root):
    shutil.copy('../shared/app_params.lsrk',root)
    vendor=Path('vendor/lower')
    for rel in ['types','consumer/params_ops','params/shown','params/params','design/packages','foundation/bytes']:
        original=Path('../vendor/contract/lower')/(rel+'.lsrk')
        assert original.read_bytes()==(vendor/original.name).read_bytes()
    shutil.copy(vendor/'types.lsrk',root)
    # params_ops already defines folds and the base byte helpers.
    # Bring in the missing constant and decimal writer once.
    body=(vendor/'params_ops.lsrk').read_text()
    const=(vendor/'params.lsrk').read_text().splitlines()[0]
    shown=(vendor/'shown.lsrk').read_text().split('// Fold records')[0]
    decimal=(vendor/'bytes.lsrk').read_text().split('fn cl_decimal(',1)[1]
    packages=(vendor/'packages.lsrk').read_text().split('// One package,')[0]
    (root/'lower.lsrk').write_text('\n'.join(['from "radix.lsrk" import base_padded',body,const,shown,'fn cl_decimal('+decimal,packages]))
