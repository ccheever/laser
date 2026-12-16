"""Publish the same sibling graph exercised by the combined check."""
import argparse
from pathlib import Path
import tempfile
import shared


def stage(destination):
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        root = Path(tmp)
        shared.stage(root)
        names = {path.name for path in root.glob('*.lsrk')
                 if not path.name.endswith('_test.lsrk')}
        listed = set(Path('shared/join.list').read_text().splitlines())
        assert listed <= names
        destination.mkdir(exist_ok=False)
        for name in sorted(names):
            (destination / name).write_bytes((root / name).read_bytes())
        return sorted(names)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination', type=Path, help='New directory under an existing scratch root')
    for name in stage(parser.parse_args().destination):
        print(name)
