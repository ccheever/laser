"""Import the same World column digest operations as the joined game."""
from pathlib import Path
import sys


def source(core):
    text = (core/'vendor/game/data/text.lsrk').read_text()
    digest = (core/'vendor/game/data/digest.lsrk').read_text()
    dense = (core/'world/dense/digest.lsrk').read_text()
    return (text + digest.replace('record GDSip:', 'pub record GDSip:')
            .replace('fn gd_hasher(', 'pub fn gd_hasher(')
            + dense[:dense.index('fn gc_twin_hash(')].replace('fn gc_twin_', 'pub fn gc_twin_'))


if __name__ == '__main__':
    Path('scratchrun_ops.lsrk').write_text(source(Path(sys.argv[1])))
