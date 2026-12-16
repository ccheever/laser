"""Expose History's per-resource hold and restore for a set of slots."""
from pathlib import Path
import re
import sys


def source(core):
    text = (core/'history/resources.lsrk').read_text()
    head = text[:text.index('// A snapshot stores')]
    return ('from "payload.lsrk" import GcPayload, GcPayloadCell, gc_payload_empty, gc_payload_share, gc_payload_restore\n'
            + re.sub(r'^(record |fn )', r'pub \1', head, flags=re.M))


if __name__ == '__main__':
    Path('capture_ops.lsrk').write_text(source(Path(sys.argv[1])))
