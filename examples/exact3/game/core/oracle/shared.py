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
    return source.replace('pub fn ', 'fn ').replace('pub record ', 'record ')


def joined():
    return ''.join(internal(directory / name) for name in (directory / 'join').read_text().splitlines())
