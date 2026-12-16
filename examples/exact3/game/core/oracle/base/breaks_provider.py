"""Publish the frozen entity layout beside Frames' slot check."""
from pathlib import Path
import re
import sys


def source(core):
    types = (core/'types.lsrk').read_text()
    frames = (core/'frames/present.lsrk').read_text()
    record, = re.findall(r'^record GcEntity:\n(?:\t.*\n)+', types, re.M)
    slot, = re.findall(r'^pub fn gc_frames_break_slot\(.*\n(?:\t.*\n)+', frames, re.M)
    return 'pub '+record+'\n'+slot


if __name__ == '__main__':
    Path('break_ops.lsrk').write_text(source(Path(sys.argv[1])))
