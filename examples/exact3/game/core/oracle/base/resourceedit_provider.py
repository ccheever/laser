"""Use the World resource guard rules for the imported writer."""
from pathlib import Path
import sys


def source(core):
    text = (core/'world/access.lsrk').read_text()
    writes = (core/'world/writes.lsrk').read_text()
    return (text + writes[:writes.index('// One logical cell')]).replace(
        '@export_abi\n', '').replace('record GcResourceAccess:', 'pub record GcResourceAccess:')


if __name__ == '__main__':
    Path('resourceedit_ops.lsrk').write_text(source(Path(sys.argv[1])))
