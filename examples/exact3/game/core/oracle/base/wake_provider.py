"""Lend Frames' deadline predicate. Keep Reads' Before tag and scope pair."""
from pathlib import Path
import re
import sys


def source(core):
    assert 'const GC_READ_BEFORE: u32=10\n' in (core/'reads/recorder.lsrk').read_text()
    assert 'const GC_FRAMES_OUTSIDE: u64=18446744073709551615\n' in (core/'frames/driver.lsrk').read_text()
    assert 'return (as_u64(a)<<32)|as_u64(b)' in (core/'looks/rows.lsrk').read_text()
    frames = (core/'frames/scopes.lsrk').read_text()
    due, = re.findall(r'^pub fn gc_frames_due\(.*\n(?:\t.*\n)+', frames, re.M)
    return due


if __name__ == '__main__':
    Path('wake_ops.lsrk').write_text(source(Path(sys.argv[1])))
