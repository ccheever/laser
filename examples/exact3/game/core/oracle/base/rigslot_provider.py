"""Reuse the Views install and projection decisions verbatim."""
from pathlib import Path
import re
import sys


def source(core):
    text = (core/'views/policy.lsrk').read_text()
    parts = []
    for name in ('gc_views_install','gc_views_projection'):
        body, = re.findall(r'^pub fn '+name+r'\(.*\n(?:\t.*\n)+', text, re.M)
        parts.append(body)
    return '\n'.join(parts)


if __name__ == '__main__':
    Path('rig_ops.lsrk').write_text(source(Path(sys.argv[1])))
