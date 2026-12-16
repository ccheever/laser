"""Compile the same loan operations as the World owner."""
from pathlib import Path
import sys


def source(core):
    text = (core/'world/scratch.lsrk').read_text()
    return (text.replace('@export_abi\n', '').replace('record GcScratch', 'pub record GcScratch')
            .replace('fn gc_scratch_live(', 'pub fn gc_scratch_live('))


if __name__ == '__main__':
    Path('scratchslot_ops.lsrk').write_text(source(Path(sys.argv[1])))
