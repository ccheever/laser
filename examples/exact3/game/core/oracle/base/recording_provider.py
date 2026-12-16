"""Publish the existing Reads recorder and operations to an importing client."""
from pathlib import Path
import re
import sys


def source(core):
    def part(file, start='', stop=''):
        text = (core/file).read_text()
        text = text[text.index(start):]
        return text[:text.index(stop)] if stop else text

    parts = [
        part('types.lsrk', 'record GcEntity:', 'record GcIdentity:'),
        part('reads/clock.lsrk'),
        part('reads/recorder.lsrk', '', 'fn gc_read_text('),
        part('reads/access.lsrk', 'fn gc_read_fits(', '// Resolve the result'),
        part('reads/read.lsrk', 'record GcRead:', 'fn gc_read_world_instance('),
        part('reads/read.lsrk', 'fn gc_read_get(', '// The landed World'),
        part('reads/read.lsrk', 'pub fn gc_read_wake(', '// Tree supplies'),
        part('reads/session.lsrk', '', '// Only an accepted effect'),
    ]
    text = '\n'.join(parts).replace('@export_abi\n', '')
    # Keep every field and body. Each public signature needs visible records.
    return re.sub(r'^(record |fn gc_read_(?:begin|enter|leave|apply|has_slot)\()',
                  r'pub \1', text, flags=re.M)


if __name__ == '__main__':
    Path('read_ops.lsrk').write_text(source(Path(sys.argv[1])))
