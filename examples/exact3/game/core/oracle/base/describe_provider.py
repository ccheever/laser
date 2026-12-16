"""Use the Content node comparison, description writer and digest directly."""
from pathlib import Path
import re
import sys


def source(core):
    def part(file, start, stop):
        text = (core/file).read_text()
        i = text.index(start)
        return text[i:text.index(stop, i)]

    data = ''.join((core/f).read_text() for f in (core/'base/join').read_text().splitlines()
                   if f.startswith('vendor/game/data/current/'))
    c = 'content/authoring.lsrk'
    text = '\n'.join([
        data.replace('pub fn ', 'fn '),
        part(c, 'const GC_CONTENT_NONE:', '\n'),
        part('content/content.lsrk', 'pub fn gc_content_hash(', '\n\n'),
        part('content/look_rows.lsrk', 'fn gc_content_same(', '\n\n'),
        part(c, 'pub fn gc_authoring_description_digest(', '// The projection of a listed type'),
        part(c, 'fn gc_content_node_equal(', '// Specialized Authored implementations'),
        part(c, 'pub fn gc_content_node_index(', '// Dispatch the five forms'),
    ]).replace('@export_abi\n', '')
    return re.sub(r'^record GcAuthoringDescription:', 'pub record GcAuthoringDescription:', text, flags=re.M)


if __name__ == '__main__':
    Path('describe_ops.lsrk').write_text(source(Path(sys.argv[1])))
