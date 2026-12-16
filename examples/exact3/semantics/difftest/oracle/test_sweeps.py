"""Negative controls for sweep reuse. Run from the crate root."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile
import unittest
from unittest.mock import patch

import category_sample
import driver_sample
import trial_sample
import digest_sample
import record_sample
import sweeps


class RebuildRequired(Exception):
    pass


class Receipts(unittest.TestCase):
    def setUp(self):
        env = patch.dict(os.environ, DT_REFRESH_SWEEPS='0')
        env.start()
        self.addCleanup(env.stop)

    def test_seeded(self):
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
            folder = Path(work)
            source = folder/'state_path_test.lsrk'
            source.write_bytes(sp.check_output([sys.executable, '-B', 'oracle/replay.py', 'state_path', folder]))
            record = Path('oracle/seeded/lead-state_path.json').resolve()
            data = json.loads(record.read_text())
            changes = data['inputs']['faults']

            def check():
                return sweeps.sweep('lead', 'state_path', source, changes)

            with patch.object(sweeps.sp, 'check_output', side_effect=RebuildRequired):
                self.assertEqual(check(), changes)
                for path in (source, folder/'text.lsrk', folder/'shared.lsrk'):
                    original = path.read_bytes()
                    path.write_bytes(original + b'\n')
                    self.assertRaises(RebuildRequired, check)
                    path.write_bytes(original)
                for key in ('K_PIN', 'EXACT3_PIN', 'DT_REFRESH_SWEEPS'):
                    with patch.dict(os.environ, {key:'1'}):
                        self.assertRaises(RebuildRequired, check)
                with patch.object(sweeps, 'runner', return_value={}):
                    self.assertRaises(RebuildRequired, check)
                changes.reverse()
                self.assertRaises(RebuildRequired, check)
                changes.reverse()
                data['failures'][0] = 'laser_test_dt_wrong status=0 result=17'
                with patch.object(Path, 'read_text', autospec=True,
                        side_effect=lambda p: json.dumps(data) if p==record else p.read_bytes().decode()):
                    self.assertRaises(AssertionError, check)

    def test_record_sample(self):
        record_sample.check_sample()
        original = Path.read_bytes
        for name in ('compare/record.lsrk', 'compare/oracle/record.hex',
                     'compare/oracle/record_replay.lsrk', 'compare/oracle/mutate.sh',
                     'compare/oracle/record-stream.tsv', 'oracle/wasm.js'):
            path = Path(name).resolve()
            def changed(p):
                return original(p) + (b'\n' if p==path else b'')
            with patch.object(Path, 'read_bytes', changed):
                self.assertRaisesRegex(RuntimeError, 'Stale gate', record_sample.check_sample)
        with patch.object(record_sample, 'imports', return_value={'json.lsrk':'other'}):
            self.assertRaisesRegex(RuntimeError, 'Stale gate', record_sample.check_sample)
        for key in ('K_PIN', 'EXACT3_PIN'):
            with patch.dict(os.environ, {key:'other'}):
                self.assertRaisesRegex(RuntimeError, 'Stale gate', record_sample.check_sample)
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
            table = Path(work)/'sample.tsv'
            table.write_text(record_sample.table.read_text().replace('SURVIVED', 'refused', 1))
            self.assertRaises(AssertionError, record_sample.validate, table)

    def check_inputs(self, sample, label, files):
        sample.check_sample()
        original = Path.read_bytes
        for name in (*files, 'vendor/base/radix.lsrk', 'oracle/group.py'):
            path = Path(name).resolve()
            def changed(p):
                return original(p) + (b'\n' if p==path else b'')
            with patch.object(Path, 'read_bytes', changed):
                self.assertRaisesRegex(RuntimeError, label, sample.check_sample)
        for key in ('K_PIN', 'EXACT3_PIN'):
            with patch.dict(os.environ, {key:'other'}):
                self.assertRaisesRegex(RuntimeError, label, sample.check_sample)

    def test_sample(self):
        self.check_inputs(category_sample, 'Stale validation', (
            'validation/verdict.lsrk', 'lead/census.lsrk', 'validation/oracle/vectors.txt',
            'validation/oracle/guards.js', 'validation/oracle/category-mutations.tsv'))

    def test_digest_sample(self):
        digest_sample.check_sample()
        original = Path.read_bytes
        for name in ('compare/digest_piece.lsrk', 'compare/stream.lsrk', 'vendor/base/digest.lsrk',
                     'compare/oracle/gate_replay.lsrk', 'compare/oracle/gate.hex',
                     'compare/oracle/digest-stream.tsv'):
            path = Path(name).resolve()
            def changed(p):
                return original(p) + (b'\n' if p==path else b'')
            with patch.object(Path, 'read_bytes', changed):
                self.assertRaisesRegex(RuntimeError, 'Stale digest', digest_sample.check_sample)
        with patch.object(digest_sample, 'imports', return_value={'digest.lsrk':'other'}):
            self.assertRaisesRegex(RuntimeError, 'Stale digest', digest_sample.check_sample)
        for key in ('K_PIN', 'EXACT3_PIN'):
            with patch.dict(os.environ, {key:'other'}):
                self.assertRaisesRegex(RuntimeError, 'Stale digest', digest_sample.check_sample)

    def test_trial_sample(self):
        self.check_inputs(trial_sample, 'Stale trials', (
            'commands/trials.lsrk', 'commands/oracle/trial_replay.lsrk', 'commands/oracle/spec.py',
            'compare/gate.lsrk', 'commands/oracle/vectors.txt', 'commands/oracle/trials-stream.tsv'))

    def test_driver_sample(self):
        self.check_inputs(driver_sample, 'Stale printer', (
            'driver/printer.lsrk', 'driver/oracle/guards.lsrk', 'driver/oracle/spec.py',
            'driver/oracle/vectors.txt', 'driver/oracle/printer-stream.tsv'))


if __name__ == '__main__':
    unittest.main()
