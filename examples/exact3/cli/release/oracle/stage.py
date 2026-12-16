"""Stage the shared CLI sources, preserving the base no_alloc contracts."""
from pathlib import Path
from tempfile import TemporaryDirectory
import diag_reader
import join


def stage(work):
    groups = ('manual', 'parse', 'release', 'catalog', 'fix')
    join.stitch(work, [r for r in join.groups() if r['group'] in groups])
    diagnostic = work / 'diagnostic.lsrk'
    if diagnostic.read_text().startswith('from "position.lsrk"'):
        with TemporaryDirectory(dir=work) as tmp:
            fragment = Path(tmp) / 'dg_reader.lsrk'
            fragment.write_text((work / 'position.lsrk').read_text() + '\n' + diagnostic.read_text())
            diag_reader.assemble(join.root, Path(tmp))
            diagnostic.write_text(fragment.read_text().removeprefix('from "fields.lsrk" import base_Decimal, base_Width\n'))
    return (work / 'joined.lsrk').read_text()
