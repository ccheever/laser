"""Project Pages' typed key directory, search and free list."""
from pathlib import Path
import re
import sys


def source(core):
    def read(name):
        return (core/'pages'/(name+'.lsrk')).read_text()
    index,walk=read('index'),read('walk')
    text = ('from "blockbind_ops.lsrk" import GcPagesCell, GcPagesRead, GcPagesEdit, '
            'gc_pages_accept_cell, gc_pages_root, gc_pages_alloc, gc_pages_free, gc_pages_own, gc_pages_room\n'
            + read('cursor') + index[index.index('fn gc_pages_insert_pair('):]
            + walk[walk.index('pub fn gc_pages_ticket('):] + read('keycells'))
    return re.sub(r'^record GcPagesBinding:', 'pub record GcPagesBinding:',
                  text.replace('@export_abi\n', ''), flags=re.M)


if __name__ == '__main__':
    Path('tickets_ops.lsrk').write_text(source(Path(sys.argv[1])))
