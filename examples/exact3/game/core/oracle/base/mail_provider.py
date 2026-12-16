"""Use the published record layouts and Delivery projections in an import graph."""
from pathlib import Path
import re
import sys


def source(core):
    types = (core/'types.lsrk').read_text()
    projections = (core/'delivery/counts.lsrk').read_text() + (core/'delivery/values.lsrk').read_text()
    parts = []
    for name in ('GcTick','GcEntity','GcSpan','GcMessage','GcCueKey','GcCue'):
        body, = re.findall(r'^record '+name+r':\n(?:\t.*\n)+', types, re.M)
        parts.append('pub '+body)
    for name in ('gc_delivery_key','gc_delivery_message','gc_delivery_cue'):
        body, = re.findall(r'^fn '+name+r'\(.*\n(?:\t.*\n)+', projections, re.M)
        parts.append(body if name=='gc_delivery_key' else 'pub '+body)
    return '\n'.join(parts)


if __name__ == '__main__':
    Path('mail_ops.lsrk').write_text(source(Path(sys.argv[1])))
