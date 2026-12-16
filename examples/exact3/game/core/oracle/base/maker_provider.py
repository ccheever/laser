"""Use Content's own computed and supplied operations in an import build."""
from pathlib import Path
import sys


def source(core):
    def part(file, start, stop):
        text = (core/'content'/file).read_text()
        i = text.index(start)
        return text[i:text.index(stop,i)]

    code = '\n'.join([
        'from "seal_hash.lsrk" import gc_content_hash',
        'from "data_shape.lsrk" import gd_utf8',
        part('content.lsrk', 'record GcContentWork:', 'fn gc_content_seed_duplicate'),
        part('content.lsrk', 'pub fn gc_content_gate(', '// A schema initializer'),
        part('command_value.lsrk', 'fn gc_content_width(', 'fn gc_content_number('),
        part('look_rows.lsrk', 'fn gc_content_same(', '// All directory offsets'),
        part('look_rows.lsrk', 'pub fn gc_content_codec(', '@export_abi'),
        part('content.lsrk', 'fn gc_content_empty_work(', '// A session lends'),
        part('content.lsrk', 'pub fn gc_content_make_blob(', '// Canonical storage'),
    ])
    return (code.replace('@export_abi\n','').replace('record GcContent', 'pub record GcContent')
            .replace('fn gc_content_empty_work(', 'pub fn gc_content_empty_work('))


if __name__ == '__main__':
    Path('maker_ops.lsrk').write_text(source(Path(sys.argv[1])))
