"""Project the same Frames request machine and Reads column registration."""
from pathlib import Path
import re
import sys


def source(core):
    text = (core/'frames/shared.lsrk').read_text()
    reads = (core/'reads/recorder.lsrk').read_text()
    tag, = re.findall(r'^const GC_READ_COLUMN:.*', reads, re.M)
    step, = re.findall(r'^pub fn gc_frames_fold_step\(.*\n(?:\t.*\n)+', text, re.M)
    assert tag == 'const GC_READ_COLUMN: u32=1'
    return step


if __name__ == '__main__':
    Path('summary_ops.lsrk').write_text(source(Path(sys.argv[1])))
