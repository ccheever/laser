"""Expose the Looks directory transition to a sibling K consumer."""
from pathlib import Path
import sys


def source(core):
    text = (core/'looks/directory.lsrk').read_text()
    action = text[text.index('record GcLooksDirectoryAction:'):]
    assert action.count('@export_abi\n') == 1
    return 'pub ' + action.replace('@export_abi\n', '')


if __name__ == '__main__':
    Path('projection_ops.lsrk').write_text(source(Path(sys.argv[1])))
