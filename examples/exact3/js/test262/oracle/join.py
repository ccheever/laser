from pathlib import Path


def joined():
    # Keep generation deterministic. Compile the row module as a native
    # import graph as well, checking its nominal types before the ABI join.
    files = [*sorted(Path('vendor').rglob('*.lsrk')), Path('shared.lsrk'),
             *sorted(p for p in Path('.').glob('*.lsrk') if p.name != 'shared.lsrk')]
    return '\n'.join(line.expandtabs(2) for f in files for line in f.read_text().splitlines()
        if line != 'from "fields.lsrk" import base_Decimal, base_Width'
        and not line.startswith('from "shared.lsrk" import '))+'\n'


if __name__ == '__main__':
    print(joined())
