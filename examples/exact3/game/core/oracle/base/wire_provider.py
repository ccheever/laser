"""Expose the vendored Game Data reader to a sibling without changing its layout."""
from pathlib import Path


def source(core, expose):
    reader = (core / 'delivery/reader.lsrk').read_text()
    codec = (core / 'delivery/vendor/game/data/codec.lsrk').read_text()
    wire = (core / 'history/vendor/game/data/wire.lsrk').read_text()
    numbers = wire[wire.index('fn gd_number('):wire.index('@export_abi\npub fn gd_wire_add(')]
    describe = wire[wire.index('@export_abi\npub fn gd_describe('):]
    if not expose:
        return numbers + describe
    reader = reader.replace('record GDReader:', 'pub record GDReader:')
    return reader + codec + numbers + describe


if __name__ == '__main__':
    import sys
    g = Path(sys.argv[1])
    text = ''.join((g/f).read_text() for f in (g / 'base/join').read_text().splitlines()
                   if f == 'base/data_text.lsrk' or f.startswith('vendor/game/data/current/'))
    Path('data_codec.lsrk').write_text(text + source(g, True))
