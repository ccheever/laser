"""Project the same Pages, World and Game Data bodies into a single sibling."""
from pathlib import Path
import re
import sys


def source(core):
    data = ''.join((core/f).read_text() for f in (core/'base/join').read_text().splitlines()
                   if f.startswith('vendor/game/data/current/'))
    pages = core/'pages'
    fields = ['pool', 'cursor', 'index', 'walk', 'rows', 'map', 'policy', 'canonical']
    ops = ''.join((pages/(f+'.lsrk')).read_text() for f in fields)
    changes = (pages/'changes.lsrk').read_text()
    ops += changes[changes.index('fn gc_paged_resource_paged_hash('):changes.index('fn gc_paged_resource_paged_difference(')]
    resources = (core/'world/resources.lsrk').read_text()
    ops += resources[resources.index('pub fn gc_resource_digest('):resources.index('fn gc_resource_hash(')]
    ops += (core/'world/hash_plan.lsrk').read_text()
    exposed = ['GcPagedMap', 'GcPagesRead', 'GcPagesEdit', 'GcResourcePlan',
               'GcResourceHash', 'gc_paged_resource_paged_hash', 'gc_pages_put', 'gc_pages_root']
    ops = re.sub(r'^(record |fn )('+'|'.join(exposed)+r')\b', r'pub \1\2', ops, flags=re.M)
    return (data.replace('pub fn ', 'fn ') + ops).replace('@export_abi\n', '')


if __name__ == '__main__':
    Path('pagehash_ops.lsrk').write_text(source(Path(sys.argv[1])))
