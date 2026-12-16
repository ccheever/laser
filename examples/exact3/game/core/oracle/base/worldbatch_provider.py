"""Use the existing World handles, ordered spawning and pending pose breaks."""
from pathlib import Path
import re
import sys


def source(core):
    def record(text, name):
        declaration, = re.findall(r'^record ' + name + r':\n(?:\t[^\n]*\n)+', text, re.M)
        return declaration

    world = core/'world'
    store = world/'vendor/game/store'
    layout = (store/'types.lsrk').read_text()
    sentinel, = re.findall(r'^const GS_NONE: .+\n', layout, re.M)
    text = ('pub ' + record((core/'types.lsrk').read_text(), 'GcEntity')
            + sentinel + record(layout, 'GsSpan') + record(layout, 'GsAllocator')
            + (store/'store/allocator.lsrk').read_text()
            + (store/'save/staged.lsrk').read_text()
            + (world/'world.lsrk').read_text() + (world/'staged.lsrk').read_text())
    text = text.replace('@export_abi\n', '').replace('pub fn ', 'fn ')
    names = ('gc_world_new', 'gc_world_staging', 'gc_world_len', 'gc_world_alive',
             'gc_world_spawn', 'gc_world_despawn', 'gc_world_break',
             'gc_world_release_breaks', 'gc_staging_entity',
             'gc_staging_commit', 'gc_staging_cancel')
    for name in names:
        assert text.count('fn ' + name + '(') == 1
        text = text.replace('fn ' + name + '(', 'pub fn ' + name + '(')
    return text


def fixture(core):
    driver = (core/'shared/stagebatch_test.lsrk').read_text()
    imports = driver[:driver.index('from "detached.lsrk"')].replace(', GdsEvent, GdsCursor', '')
    helpers = driver[driver.index('fn gc_batch_shape('):driver.index('fn gc_batch_readback(')]
    return imports + helpers.replace('fn gc_batch_', 'pub fn gc_batch_')


if __name__ == '__main__':
    Path('worldbatch_inputs.lsrk').write_text(fixture(Path(sys.argv[1])))
    Path('worldbatch_ops.lsrk').write_text(source(Path(sys.argv[1])))
