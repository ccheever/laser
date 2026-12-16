"""Use the same canonical Content hash as the complete join."""
from pathlib import Path
import sys


def source(core):
    prelude = ''.join((core/file).read_text() for file in (core/'base/join').read_text().splitlines()
                      if file.startswith('vendor/game/data/current/'))
    content = (core/'content/content.lsrk').read_text()
    body = content[content.index('pub fn gc_content_hash('):content.index('const GC_CONTENT_LIMIT:')]
    return prelude.replace('@export_abi\n', '').replace('pub fn ', 'fn ') + body


if __name__ == '__main__':
    Path('seal_hash.lsrk').write_text(source(Path(sys.argv[1])))
