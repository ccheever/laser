"""Exercise the compile-only driver with the pinned compiler and simulated failures."""
import io
import json
import os
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import check
import groups


class BuildTests(unittest.TestCase):
    def exercise(self, target=None, fault=None):
        calls = []
        capture = json.loads(Path('oracle/build.json').read_text())

        def compiler(args, **kwargs):
            self.assertEqual(args[:2], [check.laser, 'build'])
            self.assertIn('--lean', args)
            self.assertNotIn('--owner', args)
            self.assertNotIn('--emit-abi', args)
            arm = 'wasm32' if '--target=wasm32' in args else 'native'
            calls.append(arm)
            self.assertEqual(calls, ['native', 'wasm32'][:len(calls)])
            artifact = Path(args[-1])
            self.assertEqual(artifact.parent, work)
            content = (b'!<arch>\n' if arm == 'native' else b'\0asm\1\0\0\0') + b'payload'
            report = dict(ok=True, verification_mode='lean4', target=arm, wasm_bytes=len(content),
                          lean_approved=1, lean_total=2)
            if arm == target:
                if fault == 'exit':
                    return subprocess.CompletedProcess(args, 1, 'compiler failed')
                if fault == 'status':
                    report['ok'] = False
                if fault == 'lean':
                    report['verification_mode'] = 'missing'
                if fault == 'counts':
                    report['lean_total'] = 0
                if fault == 'header':
                    content = b'?' + content
                if fault == 'size':
                    report['wasm_bytes'] += 1
                if fault == 'target':
                    report['target'] = 'wrong'
            if arm != target or fault != 'missing':
                artifact.write_bytes(content)
            return subprocess.CompletedProcess(args, 0, json.dumps(report))

        with tempfile.TemporaryDirectory(dir=check.work) as temp, redirect_stdout(io.StringIO()):
            work = Path(temp)
            result = work/'build.json'
            with patch.object(check, 'work', work), patch.object(check, 'evidence', dict(check.evidence, commands=[])), \
                    patch('sys.argv', ['check.py', 'build']), patch.object(subprocess, 'run', compiler):
                if fault:
                    with self.assertRaises((RuntimeError, ValueError, FileNotFoundError)):
                        check.main()
                    self.assertEqual(calls[-1], target)
                    self.assertFalse(result.exists())
                else:
                    check.main()
                    self.assertEqual(calls, ['native', 'wasm32'])
                    self.assertEqual(json.loads(result.read_text())['commands'], capture['commands'])

    def test_compile_only(self):
        self.exercise()

    def test_without_host_tools(self):
        # Laser can start rustc internally even when the driver logs only Laser.
        with tempfile.TemporaryDirectory(dir=check.work) as folder:
            tools = Path(folder).resolve()
            for name in ('rustc', 'cargo', 'node'):
                program = tools/name
                program.write_text(
                    '#!/usr/bin/env python3\n'
                    'from pathlib import Path\n'
                    'Path(__file__).with_suffix(".called").touch()\n'
                    'raise SystemExit(85)\n')
                program.chmod(0o755)
            env = dict(os.environ, PATH=str(tools)+os.pathsep+os.environ['PATH'],
                       RUST_TREE=str(tools/'absent'))
            result = subprocess.run(['./check.sh', 'build'], env=env, timeout=1200,
                                    text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            self.assertEqual(sorted(p.stem for p in tools.glob('*.called')), [], result.stdout)
            self.assertEqual(result.returncode, 0, result.stdout)
            calls = [s for s in result.stdout.splitlines() if s.startswith('$LASER ')]
            expected = json.loads(Path('oracle/build.json').read_text())
            self.assertEqual(calls, expected['commands'])
            target, = [Path(s.removeprefix('Joined grid artifacts ')) for s in result.stdout.splitlines()
                       if s.startswith('Joined grid artifacts ')]
            report = json.loads((target/'build.json').read_text())
            self.assertEqual(report['commands'], calls)
            self.assertFalse(list(target.rglob('*.rs')))
            for name, arm in [('libgrid.a', 'native'), ('grid.wasm', 'wasm32')]:
                self.assertEqual((target/name).stat().st_size, report['build_targets'][arm]['bytes'])

    def test_failed_build_leaves_no_report(self):
        for arm in ('native', 'wasm32'):
            faults = ['exit', 'status', 'lean', 'counts', 'header', 'missing']
            if arm == 'wasm32':
                faults.extend(['size', 'target'])
            for fault in faults:
                with self.subTest(arm=arm, fault=fault):
                    self.exercise(arm, fault)

    def test_incomplete_join(self):
        landed = groups.inventory()
        names = check.source()
        source = groups.joined_source(landed, names)
        for malformed in (source.replace(Path('frame/step.lsrk').read_text(), ''),
                          source + '\n' + Path('names/area.lsrk').read_text()):
            with patch.object(groups, 'joined_source', return_value=malformed):
                with self.assertRaisesRegex(ValueError, 'production source'):
                    groups.target_source(landed, names)


if __name__ == '__main__':
    unittest.main()
