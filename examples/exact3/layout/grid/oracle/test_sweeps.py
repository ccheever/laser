"""Run from the grid root. All file substitutions stay in a scratch copy."""
import json
import os
import shutil
import tempfile
import unittest
from collections import Counter
from contextlib import contextmanager
from pathlib import Path
from unittest.mock import patch
from types import SimpleNamespace

import fixed
import groups
import seed_probe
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

    def test_stale_is_not_a_sweep_request(self):
        fixed.Cache(self.report).require_runnable()
        for pin in ('compiler','rust','rustc','host'):
            with self.subTest(pin=pin):
                cache = fixed.Cache(dict(self.report, **{pin:'other'}))
                self.assertEqual(set(cache.blocked), set(self.saved))
                with self.assertRaisesRegex(ValueError, 'No fixed pass started'):
                    cache.require_runnable()
        for path, group in [('frame/oracle/suite.py','frame'),
                            ('shared.lsrk','frame'),
                            ('vendor/base/007/text.lsrk','names')]:
            with self.subTest(path=path), changed(path, b'\n'):
                cache = fixed.Cache(self.report)
                self.assertIn(group,cache.blocked)
                with self.assertRaises(ValueError):
                    cache.require_runnable()
        with changed('names/resolve.lsrk', b'\n'):
            cache = fixed.Cache(self.report)
            self.assertNotIn('names/resolve.lsrk',cache.blocked['names'])
            self.assertIn('names/area.lsrk',cache.blocked['names'])
        with changed('frame/oracle/vectors.tsv', b'\n'):
            cache = fixed.Cache(self.report)
            self.assertEqual(set(self.saved)-set(cache.hits), {'frame'})
            cache.require_runnable()
        # Inspect the coordinator's plan only. Do not run any faults.
        freeze = fixed.Cache(self.report,freeze=True)
        self.assertEqual(freeze.hits,{})
        freeze.require_runnable()

    def test_partial_changed_corpora(self):
        for name, path in [('sizing','sizing/oracle/traces.tsv'),
                           ('geometry','geometry/oracle/full/vectors.bin.gz'),
                           ('place','place/oracle/vectors.txt')]:
            before = self.saved[name]['inputs']
            after = dict(before, **{path:'changed'})
            self.assertTrue(fixed.unchanged_targets(name, before, after))
            for _, corpus in fixed.witnesses(name,before):
                if corpus:
                    after[corpus] = 'changed'
            if name == 'place':
                self.assertEqual(fixed.unchanged_targets(name, before, after),['place/owner.lsrk'])
                after['place/owner.lsrk'] = 'changed'
            self.assertFalse(fixed.unchanged_targets(name, before, after))

    def test_staged_provider_probes(self):
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as directory:
            work = Path(directory)
            for name in self.saved.keys()-{'names'}:
                with self.subTest(group=name):
                    group = Path(name)
                    folder = groups.group_directory(group,work)
                    if folder == group:
                        folder = Path(shutil.copytree(group,work/name))
                    fixed.stage(folder, name, None, fast=True)
                    groups.validate_staged_tests(folder)
                    script = folder/'oracle'/('check.py' if name in ('place','tracks','sizing') else 'suite.py')
                    source = script.read_text()
                    self.assertEqual(source.count('if grid_first_mismatch('), 1)
                    self.assertIn('reject=True', source.split('if grid_first_mismatch(')[1])
                    compile(source, str(script), 'exec')

    def test_probe_requires_passing_control(self):
        def answer(value):
            return SimpleNamespace(stdout=value,returncode=0)
        path = Path('probe.lsrk')
        path.write_text('pub fn test_gd_case() -> bool:\n\treturn true\n')
        with patch('subprocess.run', side_effect=[answer('1')]) as invoke:
            self.assertFalse(seed_probe.grid_first_mismatch('laser',path,'',''))
            self.assertEqual(invoke.call_count,1)
        with patch('subprocess.run', side_effect=[answer('0'),answer('1'),answer('0'),answer('?')]) as invoke:
            self.assertTrue(seed_probe.grid_first_mismatch('laser',path,'',''))
            self.assertFalse(seed_probe.grid_first_mismatch('laser',path,'',''))
            self.assertFalse(seed_probe.grid_first_mismatch('laser',path,'',''))
            self.assertEqual(invoke.call_count,4)
            self.assertTrue(all(c.args[0][1] == 'run' for c in invoke.call_args_list))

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

    def test_refusal_stages(self):
        import audit
        pending = self.report.get('fixed_pending')
        if pending:
            audit.refusal_stages(pending)
            path = Path('oracle/refusal-stages.tsv')
            with changed(path, b'sizing\tbad\tfast\twrong\n'), self.assertRaises(AssertionError):
                audit.refusal_stages(pending)

    def test_mixed_profiles(self):
        import audit
        result = self.report['group_evidence']['sizing']
        audit.sizing_checks(result)
        for mode in ('debug_wrapping','release_checked'):
            stats = result['release_sweep'][mode]
            with patch.dict(stats, axes_done=stats['axes_done']+1), self.assertRaises(AssertionError):
                audit.sizing_checks(result)

    def test_deferred_witnesses(self):
        import audit
        pending = self.report.get('fixed_pending', {}).get('sizing', {})
        result = self.report['group_evidence']['sizing']['rung2']
        self.assertEqual(audit.replay_checks(Path('sizing'), result, pending), len(result['rejected']))
        if pending:
            one = next(iter(pending))
            for bad in ({}, {**pending, one:dict(pending[one],case='other')},
                        {k:v for k,v in pending.items() if k!=one}):
                with self.assertRaises(AssertionError):
                    audit.replay_checks(Path('sizing'), result, bad)
            with self.assertRaises(ValueError):
                fixed.verify(dict(self.report, fixed_pending={}))

    def test_cap(self):
        counts = {n: fixed.limit(n, row['inputs']) for n, row in self.saved.items()}
        combined = Counter()
        for name, paths in counts.items():
            self.assertEqual(sum(paths.values()), self.saved[name]['faults'] + len(self.saved[name].get('pending', {})))
            combined.update(paths)
            for _, corpus in fixed.witnesses(name, self.saved[name]['inputs']):
                if corpus:
                    self.assertIn(corpus, self.saved[name]['inputs'])
        self.assertLessEqual(max(combined.values()), 40)
        self.assertEqual(counts['place']['place/owner.lsrk'],5)
        self.assertNotIn('sizing/oracle/private.lsrk',counts['sizing'])
        with patch('fixed.limit', return_value=Counter({'joined.lsrk':4})), self.assertRaisesRegex(
                ValueError, 'across providers'):
            fixed.Cache(self.report, freeze=True)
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
