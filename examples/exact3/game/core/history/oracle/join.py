"""Use the lead order. Select whole provider declarations called by History."""
from pathlib import Path
import re


def parts(root, manifest='join'):
    return [root / n for n in (root / manifest).read_text().splitlines() if n and not n.startswith('#')]


def read(paths):
    return ''.join(f.read_text().rstrip() + '\n' for f in paths)


def production(core, group, extra=''):
    # Same transitive provider selection as queue/oracle/join.py. The lead
    # supplies the complete providers once in the crate-level build.
    body = read(parts(group)) + extra
    providers = read(parts(core, 'base/join') + parts(core / 'delivery')
                     + [core / 'world/world.lsrk', core / 'world/boundary.lsrk']
                     + parts(core / 'events') + parts(core / 'queue'))
    blocks = {}
    pattern = r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+).*\n(?:[\t ].*\n|\n|//.*\n)*'
    for m in re.finditer(pattern, providers, re.M):
        assert m[1] not in blocks, m[1]
        blocks[m[1]] = m[0]
    needed = set(re.findall(r'\w+', body)) | {'gc_sim_set_args', 'gc_queue_trace', 'gc_outbox_message',
                                              'gc_outbox_new', 'gc_delivery_new'}
    while True:
        count = len(needed)
        for key in list(needed):
            if key in blocks:
                needed.update(re.findall(r'\w+', blocks[key]))
        if len(needed) == count:
            break
    return ''.join(block for name, block in blocks.items() if name in needed) + body
