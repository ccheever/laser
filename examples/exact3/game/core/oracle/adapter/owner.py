"""Build the persistent owners and their private Rust session bindings."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
core = here.parents[1]
sys.path.insert(0, str(here.parent))
from imports import provider


def private_source(paths, owner):
    # The native owner entry must contain all executable code. Keep
    # the joined library as the sole exporter of the ordinary ABI.
    code = ''.join((core/p).read_text() for p in paths)
    code = code.replace('@export_abi\npub fn ', 'fn ')
    assert '@export_abi' not in code
    return code + (core/owner).read_text()


def stage_source():
    return private_source(['vendor/game/data/current/primitives.lsrk', 'vendor/game/data/current/text.lsrk', 'world/staging_keys.lsrk'], 'world/stage_owner.lsrk')


def scratch_source():
    return private_source(['vendor/game/data/current/primitives.lsrk',
                           'vendor/game/data/current/text.lsrk',
                           'world/scratch.lsrk', 'world/epochs.lsrk'],
                          'world/scratch_owner.lsrk')


def build(out):
    units = [
        ('break', 'GcBreakPage', 'breaks', (core/'world/break_owner.lsrk').read_text()),
        ('stage', 'GcStageKeys', 'stage', stage_source()),
        ('scratch', 'GcScratchLoans', 'scratch', scratch_source()),
        ('column', 'GcStageDirectory', 'columns', (core/'world/column_owner.lsrk').read_text()),
        ('cell', 'GcResourceCells', 'cells', private_source(
            ['world/writes.lsrk','world/cells.lsrk'], 'world/cell_owner.lsrk')),
        ('guard', 'GcResourceGuards', 'guards', private_source(
            ['world/access.lsrk'], 'world/guard_owner.lsrk')),
        ('list', 'GcResourceLists', 'lists', private_source(
            ['world/vendor/game/store/base/listed_slot.lsrk'], 'world/list_owner.lsrk')),
    ]
    for kind, owner, archive, code in units:
        directory = out/(kind+'-owner')
        stem = kind+'_owner'
        binding = directory/'abi'/(stem+'.rs')
        library = out/f'lib{archive}.a'
        sources = {stem+'.lsrk': code}
        if kind == 'break':
            sources['fields.lsrk'] = provider(['GcEntity'])
        if directory.exists():
            assert binding.is_file() and library.stat().st_size
            for name, text in sources.items():
                assert (directory/name).read_text() == text
        else:
            directory.mkdir()
            for name, text in sources.items():
                (directory/name).write_text(text)
            subprocess.run([os.environ['LASER'], 'build', stem+'.lsrk',
                            '--owner', owner, '--release', '--lean',
                            '--emit-abi', 'abi', '--static-lib', library],
                           cwd=directory, check=True)
        yield stem, archive, binding


if __name__ == '__main__':
    for _, _, binding in build(Path(sys.argv[1]).resolve()):
        print('Built', binding)
