"""Resolve shared K imports for the selected production groups."""
from pathlib import Path
import re
import tempfile

from source import assemble as assemble_groups, plan


IMPORT = re.compile(r'^from "(xtc_[a-z0-9_]+|lease|paths)\.lsrk" import ', re.M)


def shared_imports(root, files):
    """Follow shared siblings by their published filenames, once per build."""
    pending = list(files)
    modules = {}
    while pending:
        caller = pending.pop()
        for stem in IMPORT.findall(caller.read_text()):
            name = stem+'.lsrk'
            if name in modules:
                continue
            folder = root/'shared'
            if stem != 'lease':
                folder = folder/stem.removeprefix('xtc_')
            module = folder/name
            if not module.is_file():
                raise ValueError(f'{caller.name} imports missing shared module {module.relative_to(root)}')
            modules[name] = module
            pending.append(module)
    return modules


def assemble(root, work, selected=None):
    graph = plan(root, selected)
    files = [path for group in graph.values() for path in group]
    # Storage keeps its direct imports outside its body order. Follow them
    # before invoking the lower-level assembler, just like in its own replay.
    prefix = ''
    if 'storage' in graph:
        header = root/'storage/imports.lsrk'
        if header not in files:
            files.append(header)
            prefix = header.read_text()
    siblings = shared_imports(root, files)
    if not siblings:
        return assemble_groups(root, work, selected)

    # The low-level assembler and both group wrappers are pinned in saved
    # sweep inputs. Give it a temporary sibling search path. The upstream
    # base snapshot and all group files remain untouched.
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        view = Path(tmp)
        base = view/'vendor/base'
        base.mkdir(parents=True)
        for parent, skip in ((root,'vendor'), (root/'vendor','base')):
            for child in parent.iterdir():
                if child.name != skip:
                    (view/child.relative_to(root)).symlink_to(child.resolve())
        for module in [*sorted((root/'vendor/base').glob('*.lsrk')), *siblings.values()]:
            (base/module.name).symlink_to(module.resolve(strict=True))
        text = assemble_groups(view, work, selected)
    if prefix:
        text = prefix+text
        (work/'xtc.lsrk').write_text(text)
    return text
