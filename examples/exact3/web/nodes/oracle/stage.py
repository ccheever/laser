"""Stage the complete dependency graph without editing any vendored module."""
import shutil
from pathlib import Path

def stage_modules(work):
    shutil.copy('../types.lsrk',work)
    for f in Path('vendor/base/006').glob('*.lsrk'):
        assert f.read_bytes() == (Path('../../base/snapshot/006')/f.name).read_bytes()
        shutil.copy(f,work)
    for f in Path('vendor/contract').glob('*.lsrk'):
        shutil.copy(f,work)
    shutil.copy('../sanitize/sanitize.lsrk',work)

    stage_images(Path('..'),work)

def stage_images(root,work):
    images=root/'images'
    imports='from "number.lsrk" import base_digits\nfrom "text.lsrk" import base_validate\nfrom "digest.lsrk" import base_sha256\n'
    (work/'images.lsrk').write_text(imports+(images/'bytes.lsrk').read_text()+'\n'+(images/'paths.lsrk').read_text())

def sources():
    parts=[Path(x) for x in Path('order').read_text().splitlines()]
    assert set(Path('.').glob('*.lsrk'))=={p for p in parts if p.parent==Path('.')}
    return '\n'.join(p.read_text() for p in parts)
