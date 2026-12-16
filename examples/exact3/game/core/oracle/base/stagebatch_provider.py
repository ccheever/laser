"""Use the World saved column lookup from both the sibling and flat joins."""
from pathlib import Path
import sys


def source(core):
    return (core/'world/columns.lsrk').read_text()


if __name__ == '__main__':
    Path('stagebatch_ops.lsrk').write_text(source(Path(sys.argv[1])))
