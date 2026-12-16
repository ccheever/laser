"""Join host entry points after the existing portable index fragments."""
from pathlib import Path
from schema import imported_owner
from sources import body as portable, inline


def tree_template(narrow):
    source = portable(narrow)
    first = source.index('// The original tree stays valid')
    end = source.index('fn cp_index_place', first)
    return source[:first] + '// FRAGMENT\n' + source[end:]


def body(narrow=False):
    source = tree_template(narrow).replace('// FRAGMENT', inline('index/host/sum_tree.lsrk'))
    start = source.index('\tif op==52:')
    end = source.index('\tif op>=43 and op<=46:', start)
    call = '\tif op==52: return cp_index_receive(edit s:, edit msg:)\n'
    source = source[:start] + call + source[end:]
    start = source.index('fn cp_index_host(')
    return (source[:start] + inline('index/host/work.lsrk') + source[start:]
            + inline('index/host/geometry.lsrk'))


def owner():
    return imported_owner(body()) + Path('index/owner.lsrk').read_text()
