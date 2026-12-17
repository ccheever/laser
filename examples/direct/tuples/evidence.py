"""@ref LLP 0048.006#revision — stable evidence from exact replays."""
import json
from pathlib import Path
import sys

from measure import KERNELS, FORWARD


def record(root, series):
    for tag, (_, bodies) in series.items():
        for (name, digest), symbol in zip(bodies, ('primary','secondary','prior')):
            d = root/tag
            evidence = json.loads((d/(name+'.json')).read_text())
            words = json.loads((d/(symbol+'.rs')).read_text().removeprefix('&'))
            assert len(words)==evidence['direct_linked_words']==evidence['source_words']
            assert digest==evidence['direct_leaf_blake3']
            assert evidence['passed'] and evidence['direct_site_checked']
            assert evidence['test_only'] and not evidence['selectable'] and not evidence['proved']
            row = {k:v for k,v in evidence.items() if not k.endswith('_ms') and k!='compiler'}
            row['words'] = [f'{w:08x}' for w in words]
            yield name, row


if __name__ == '__main__':
    rows = dict(record(Path(sys.argv[1]),KERNELS))
    follow = dict(record(Path(sys.argv[2]),FORWARD))
    assert rows['unsupported']==follow['unsupported']
    print(json.dumps(rows | follow, sort_keys=True, indent=2))
