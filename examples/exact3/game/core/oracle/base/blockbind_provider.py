"""Project Pages' real typed root, fork, write and release operations."""
from pathlib import Path
import re
import sys


def source(core):
    def part(file, start, end):
        text = (core/'pages'/(file+'.lsrk')).read_text()
        i = text.index(start)
        return text[i:text.index(end, i)]
    blocks = 'blocks'
    text = '\n'.join([
        part('pool', 'const GC_PAGES_WIDTH:', 'pub fn gc_paged_map_first_key('),
        part('index', 'fn gc_pages_own(', 'fn gc_pages_insert_pair('),
        part('rows', 'fn gc_pages_digit(', 'fn gc_pages_row('),
        part(blocks, 'record GcPagesBlock:', 'pub fn gc_pages_blocks_next('),
        part(blocks, 'pub fn gc_pages_swap_plan(', '// The last legal'),
        (core/'pages/cells.lsrk').read_text(),
    ])
    text = text.replace('@export_abi\n', '')
    return re.sub(r'^(record |fn )', r'pub \1', text, flags=re.M)


if __name__ == '__main__':
    Path('blockbind_ops.lsrk').write_text(source(Path(sys.argv[1])))
