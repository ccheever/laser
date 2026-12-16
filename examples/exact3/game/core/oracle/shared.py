"""Restrict cross-file visibility to the combined module when source joining."""
from pathlib import Path
import re

directory = Path(__file__).resolve().parents[1] / 'shared'


def internal(path):
    source = path.read_text()
    if path.parent != directory:
        return source
    # Exporting a function that borrows an arena is not a host ABI.
    # This projection leaves all bodies and record fields unchanged.
    assert '@export_abi' not in source
    # Shared siblings already appear once in the ordered manifest.
    for line in source.splitlines(keepends=True):
        if line.startswith('from '):
            dependency = line.split('"')[1]
            if dependency == 'data_codec.lsrk':
                assert (directory.parent/'history/vendor/game/data/wire.lsrk').is_file()
            elif dependency == 'data_shape.lsrk':
                assert (directory.parent/'base/data.join').is_file()
            else:
                assert dependency in (directory / 'join').read_text().splitlines()
            source = source.replace(line, '')
    return source.replace('pub fn ', 'fn ').replace('pub record ', 'record ')


def with_meter(world_types):
    """Use the shared meter's exact counter record in the World and Core joins."""
    pattern = r'^record GsPresentWork:\n(?:\t[^\n]*\n)+'
    original, = re.findall(pattern, world_types, re.M)
    published, = re.findall(pattern, internal(directory/'meter.lsrk'), re.M)
    if original != published:
        raise ValueError('Store meter and World disagree on GsPresentWork')
    # Preserve the line map for diagnostics. Standalone World clients
    # without shared/join continue to use their original Store source.
    return world_types.replace(original, '\n' * original.count('\n'), 1)


def joined():
    return ''.join(internal(directory / name) for name in (directory / 'join').read_text().splitlines())
