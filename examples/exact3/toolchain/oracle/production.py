"""Add landed group dependencies without changing either isolated replay recipe."""
from pathlib import Path
import tempfile

from source import assemble as assemble_groups, plan


def assemble(root, work, selected=None):
    graph = plan(root, selected)
    storage = 'storage' in graph
    transport = 'transport' in graph
    if not storage and not transport:
        return assemble_groups(root, work, selected)

    # The low-level assembler and both group wrappers are pinned in saved
    # sweep inputs. Give it a temporary sibling search path. The upstream
    # base snapshot and all group files remain untouched.
    shared = root/'shared'
    siblings = [shared/'lease.lsrk', shared/'paths/paths.lsrk']
    if storage:
        siblings.extend(shared/name/('xtc_'+name+'.lsrk') for name in ('parent','complete','index'))
    if transport:
        siblings.extend(shared/name/('xtc_'+name+'.lsrk') for name in ('parts','download','transfer'))
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        view = Path(tmp)
        base = view/'vendor/base'
        base.mkdir(parents=True)
        for parent, skip in ((root,'vendor'), (root/'vendor','base')):
            for child in parent.iterdir():
                if child.name != skip:
                    (view/child.relative_to(root)).symlink_to(child.resolve())
        for module in [*sorted((root/'vendor/base').glob('*.lsrk')), *siblings]:
            (base/module.name).symlink_to(module.resolve(strict=True))
        text = assemble_groups(view, work, selected)
    if storage and root/'storage/imports.lsrk' not in graph['storage']:
        text = (root/'storage/imports.lsrk').read_text()+text
        (work/'xtc.lsrk').write_text(text)
    return text
