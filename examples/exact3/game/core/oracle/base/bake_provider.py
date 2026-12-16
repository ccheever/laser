"""Expose Content's bake, provider selection, checked rows and lookup."""
from pathlib import Path
import re
import sys


def source(core):
    data = ''.join((core/f).read_text() for f in (core/'base/join').read_text().splitlines()
                   if f.startswith('vendor/game/data/current/'))
    rows = (core/'content/look_rows.lsrk').read_text()
    read = (core/'content/look_read.lsrk').read_text()
    body = rows[:rows.index('// A source insert')] + read[:read.index('// The caller passes the selected provider')]
    return (data.replace('pub fn ', 'fn ') +
            re.sub(r'^(record |fn )', r'pub \1', body, flags=re.M)).replace('@export_abi\n', '')


if __name__ == '__main__':
    Path('bake_ops.lsrk').write_text(source(Path(sys.argv[1])))
