"""An accepted cache key must reject every independently changed replay input."""
import json
import os
from pathlib import Path
import shutil
import tempfile
from unittest.mock import patch

from seed_cache import reuse
from source import assemble
from sweep_inputs import verify


def check(root):
    with tempfile.TemporaryDirectory() as tmp:
        tree = Path(tmp)/'toolchain'
        shutil.copytree(root, tree, symlinks=True)
        work = Path(tmp)/'build'
        work.mkdir()
        receipt = tree/'payload/evidence.json'
        data = json.loads(receipt.read_bytes())
        count = data['rungs']['2']['mutations_refused']
        source = assemble(tree, work, {'payload'})

        def hit():
            rungs = {'1': {'commands': []}, '2': {'commands': [], 'wasm32': 1}}
            return reuse(tree, 'payload', work, source, rungs, count)

        def stale():
            try:
                verify(tree)
            except ValueError:
                return True
            return False

        assert hit() and not stale()
        paths = [tree/'oracle'/name for name in ('private.lsrk', 'vectors.jsonl', 'directories.jsonl',
                                                 'wasm.js', 'replay.py', 'check.py')]
        paths.extend((tree/'vendor/base/text.lsrk', tree/'types.lsrk', tree/'payload/walk.lsrk',
                      tree/'shared/entries/xtc_entries.lsrk'))
        for p in paths:
            raw = p.read_bytes()
            p.write_bytes(raw+b'\n')
            source = assemble(tree, work, {'payload'})
            assert not hit() and stale(), p
            p.write_bytes(raw)
        source = assemble(tree, work, {'payload'})
        with patch.dict(os.environ, K_PIN='0'*40):
            assert not hit() and stale()
        assert hit() and not stale()
        data['rungs']['2']['commands'][-1]['exit'] = 0
        receipt.write_text(json.dumps(data))
        try:
            hit()
        except ValueError:
            print(len(paths), 'input changes, a compiler change and a false refusal detected')
        else:
            raise AssertionError('accepted a successful mutation')


if __name__=='__main__':
    check(Path.cwd())
