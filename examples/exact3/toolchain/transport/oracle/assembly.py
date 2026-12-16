"""Stage the lead's newly published siblings until source.py lists them."""
from pathlib import Path
import shutil
import tempfile

from source import assemble as lead_assemble


def assemble(root, work, selected=None):
    # No changes to the lead assembler or to the original dependency tree.
    # Its base directory is the search path for sibling imports. Populate
    # that search path only inside this build, using the published sources.
    with tempfile.TemporaryDirectory(dir=work) as folder:
        view = Path(folder)
        for child in root.iterdir():
            if child.name != 'vendor':
                (view/child.name).symlink_to(child)
        base = view/'vendor/base'
        base.mkdir(parents=True)
        for child in (root/'vendor').iterdir():
            if child.name != 'base':
                (view/'vendor'/child.name).symlink_to(child)
        for child in (root/'vendor/base').glob('*.lsrk'):
            (base/child.name).symlink_to(child)
        for group in ('download', 'transfer'):
            name = 'xtc_' + group + '.lsrk'
            (base/name).symlink_to(root/'shared'/group/name)
        source = lead_assemble(view, work, selected)
    for relative in ('parts/xtc_parts.lsrk', 'lease.lsrk', 'paths/paths.lsrk'):
        shutil.copyfile(root/'shared'/relative, work/Path(relative).name)
    return source
