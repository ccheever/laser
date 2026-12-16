"""Restrict cross-file visibility to the combined module when source joining."""
from pathlib import Path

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


def joined():
    return ''.join(internal(directory / name) for name in (directory / 'join').read_text().splitlines())
