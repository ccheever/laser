"""Use Events' exact contact layouts, action rules and save writer."""
from pathlib import Path
import re
import sys


def source(core):
    wire = (core/'events/wire.lsrk').read_text()
    contacts = (core/'events/contacts.lsrk').read_text()
    blocks = ['from "data_shape.lsrk" import gd_put\n']
    for name in ['GC_EVENTS_BAD', 'gc_events_word', 'GcEventsAnchorRow', 'GcEventsHeldRow',
                 'gc_events_transition', 'gc_events_held_less', 'gc_events_held_bytes']:
        block, = re.findall(r'^(?:pub )?(?:fn|const|record) '+name+r'\b.*\n(?:\t.*\n)*',
                            wire+'\n'+contacts, re.M)
        if name.startswith('Gc') or name in ('gc_events_transition', 'gc_events_held_less', 'gc_events_word', 'gc_events_held_bytes'):
            block = 'pub ' + block
        blocks.append(block)
    return '\n'.join(blocks)


if __name__ == '__main__':
    Path('anchor_ops.lsrk').write_text(source(Path(sys.argv[1])))
