"""One join for the build and each isolated mutation."""
from pathlib import Path

def join(paths, work):
    fragments=[]
    for f in paths:
        path=Path(f)
        if f.startswith('part') and f[4].isdigit():
            path=work/path
        src=path.read_text()
        # Copy entire exported functions verbatim. The rest of game/data
        # relies on records and number formatting that FX never uses.
        if f.startswith('vendor/data/'):
            name={'text':'gd_utf8','digest':'gd_fnv'}[path.stem]
            start=src.index('@export_abi\npub fn '+name+'(')
            src=src[start:src.index('\n\n',start)]
        fragments.append(src)
    return '\n'.join(fragments)
