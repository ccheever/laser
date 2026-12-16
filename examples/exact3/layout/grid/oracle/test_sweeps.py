"""Run from the grid root. All file substitutions stay in a scratch copy."""
import json
import os
import shutil
import tempfile
import unittest
from contextlib import contextmanager
from pathlib import Path
from unittest.mock import patch

import fixed
import sweep


@contextmanager
def changed(path, suffix):
    path = Path(path)
    before = path.read_bytes()
    try:
        path.write_bytes(before+suffix)
        yield
    finally:
        path.write_bytes(before)


class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root = Path.cwd()
        cls.temp = tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR'])
        os.chdir(shutil.copytree(cls.root, Path(cls.temp.name)/'grid'))
        cls.report = json.loads(Path('evidence.json').read_text())
        cls.saved = json.loads(fixed.INDEX.read_text())['groups']

    @classmethod
    def tearDownClass(cls):
        os.chdir(cls.root)
        cls.temp.cleanup()

    def test_fixed_dependencies(self):
        self.assertEqual(set(fixed.Cache(self.report).hits), set(self.saved))
        for path, affected in [
            ('frame/oracle/vectors.tsv', {'frame'}),
            ('frame/oracle/suite.py', {'frame'}),
            ('names/resolve.lsrk', {'names'}),
            ('shared.lsrk', set(self.saved)),
            ('vendor/layout/unit/lib.lsrk', set(self.saved)-{'names','place'}),
            ('vendor/base/007/text.lsrk', {'names'}),
        ]:
            with self.subTest(path=path), changed(path, b'\n'):
                self.assertEqual(set(self.saved)-set(fixed.Cache(self.report).hits), affected)
        self.assertFalse(fixed.Cache(dict(self.report, compiler='old')).hits)

    def test_outcomes(self):
        cache = fixed.Cache(self.report)
        frame = self.report['group_evidence']['frame']
        for name, corpus in [('frame', frame), ('place', self.report['group_evidence']['place'])]:
            key, digest = ('fixtures','sha256') if name == 'place' else ('rung2','vector_sha256')
            with patch.dict(corpus[key], {digest:'changed'}), self.assertRaises(ValueError):
                cache.check_replay(name, corpus)
        with self.assertRaises(ValueError):
            fixed.verify(dict(self.report, fixed_reused={'frame': 0}))
        with patch.dict(frame['rung2'], rejected=[]), self.assertRaises(ValueError):
            fixed.verify(self.report)

    def test_cap(self):
        counts = {n: fixed.limit(n, row['inputs']) for n, row in self.saved.items()}
        self.assertLessEqual(max(max(c.values()) for c in counts.values()), 40)
        path = Path('frame/oracle/mutations.tsv')
        first = path.read_bytes().splitlines(keepends=True)[0]
        with changed(path, first*41), self.assertRaises(ValueError):
            fixed.limit('frame', self.saved['frame']['inputs'])

    def test_sample(self):
        entries = json.loads(sweep.index.read_text())
        with patch('sweep.subprocess.run') as invoke:
            for path in sweep.files():
                args = sweep.commands(path)
                self.assertEqual(args[args.index('--max')+1], '40')
                self.assertEqual(args[args.index('--jobs')+1], '2')
                self.assertIn('--fast', args)
                self.assertIn('--run', args)
                self.assertTrue(sweep.triggers(path).keys() <= sweep.inputs(path).keys())
                sweep.sample(path)
            invoke.assert_not_called()
        target = Path('names/resolve.lsrk')
        with changed(target, b'\n'):
            stale = [p for p in sweep.files() if entries[str(p)]['triggers'] != sweep.triggers(p)]
            self.assertEqual(stale,[target])
            with self.assertRaises(ValueError):
                sweep.verify()
        with changed('oracle/vectors.tsv', b'\n'), self.assertRaises(ValueError):
            sweep.verify()
        table = Path('oracle/mutation-sample.tsv').read_text().splitlines()
        refused = next(r for r in table if r.startswith(str(target)+'\t') and 'refused' in r)
        explained = next(r for r in table if r.startswith('names/query.lsrk\t') and 'SURVIVED' in r)
        self.assertEqual(len(sweep.checked_rows(table[0]+'\n'+explained,Path('names/query.lsrk'))),1)
        with self.assertRaises(ValueError):
            sweep.checked_rows(table[0]+'\n'+refused.replace('refused','SURVIVED'),target)


if __name__ == '__main__':
    unittest.main()
