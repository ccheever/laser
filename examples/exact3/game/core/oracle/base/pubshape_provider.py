"""Project the same sorted UTF-8 name table as Looks."""
from pathlib import Path
import sys


def source(core):
    text = (core/'looks/name_work.lsrk').read_text()
    return 'from "data_shape.lsrk" import gd_utf8\n' + text.replace('@export_abi\n', '')


if __name__ == '__main__':
    Path('pubshape_ops.lsrk').write_text(source(Path(sys.argv[1])))
