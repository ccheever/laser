"""Build the persistent owners and their private Rust session bindings."""
from pathlib import Path
import os
import subprocess
import sys

here = Path(__file__).resolve().parent
core = here.parents[1]
sys.path.insert(0, str(here.parent))
from imports import provider


def stage_source():
    # The native owner entry must contain all executable code. Keep
    # the joined library as the sole exporter of the ordinary ABI.
    paths = ['vendor/game/data/text.lsrk', 'world/staging_keys.lsrk']
    code = ''.join((core/p).read_text() for p in paths)
    code = code.replace('@export_abi\npub fn ', 'fn ')
    assert '@export_abi' not in code
    return code + (core/'world/stage_owner.lsrk').read_text()


def build(out):
    units = [
        ('break', 'GcBreakPage', 'breaks', (core/'world/break_owner.lsrk').read_text()),
        ('stage', 'GcStageKeys', 'stage', stage_source()),
        ('column', 'GcStageDirectory', 'columns', (core/'world/column_owner.lsrk').read_text()),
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
