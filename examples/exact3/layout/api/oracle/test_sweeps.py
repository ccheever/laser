"""Run with python3 -B oracle/test_sweeps.py in the check environment."""
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import mutate
import roots
from storage import typed
import session
import seams
import sweeps


class SweepTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=sweeps.OUT)
        self.addCleanup(tmp.cleanup)
        self.out = Path(tmp.name)
        for module in (sweeps, mutate, session, roots, typed):
            replacement = patch.object(module, "OUT", self.out)
            replacement.start()
            self.addCleanup(replacement.stop)
        env = patch.dict(os.environ, LA_FORCE_SWEEPS="0", LA_BINDING=str(self.out/"layout.rs"))
        env.start()
        self.addCleanup(env.stop)
        self.files = [self.out/"input.bin"]
        self.files[0].write_bytes(b"fixture")
        self.cases = [("one", "true", "false")]
        self.evidence = {}

    def check(self, execute, source="true"):
        return sweeps.sweep("example", self.cases, source, self.files, execute, self.evidence)

    def test_exact_inputs_only(self):
        calls = []
        def execute():
            calls.append(1)
            return {"one": 1}

        self.check(execute)
        self.assertFalse(self.evidence["example"]["reused"])
        self.assertEqual(self.check(execute), {"one": 1})
        self.assertTrue(self.evidence["example"]["reused"])
        self.assertEqual(len(calls), 1)
        self.files[0].write_bytes(b"other")
        self.check(execute)
        self.check(execute, "other source")
        self.cases = [("one", "other", "different")]
        self.check(execute, "other source")
        with patch.dict(os.environ, LA_FORCE_SWEEPS="1"):
            self.check(execute, "other source")
        self.assertEqual(len(calls), 5)

    def test_changed_compiler_pin(self):
        self.check(lambda: {"one": 1})
        pins = sweeps.provenance()
        pins["compiler_pin"] = "0"*40
        with patch.object(sweeps, "provenance", return_value=pins), \
             patch.object(sweeps, "check_pin") as check_pin:
            self.assertEqual(self.check(lambda: {"one": 2}), {"one": 2})
            self.assertTrue(check_pin.called)
            self.assertFalse(self.evidence["example"]["reused"])

    def test_damaged_record(self):
        self.check(lambda: {"one": 1})
        path = self.out/"sweeps/example.json"
        record = json.loads(path.read_text())
        record["results"]["one"] = 2
        path.write_text(json.dumps(record))
        self.assertEqual(self.check(lambda: {"one": 3}), {"one": 3})
        path.write_text("{")
        self.assertEqual(self.check(lambda: {"one": 4}), {"one": 4})

    def test_failed_or_incomplete_sweep_is_never_saved(self):
        def changed():
            self.files[0].write_bytes(b"changed while running")
            return {"one": 1}

        def failed():
            raise AssertionError("surviving seed")

        with self.assertRaises(AssertionError):
            self.check(failed)
        for execute in (changed, lambda: {}):
            with self.assertRaises(RuntimeError):
                self.check(execute)
        self.assertFalse((self.out/"sweeps/example.json").exists())

    def test_failed_forced_run_invalidates_previous_result(self):
        self.check(lambda: {"one": 1})
        with patch.dict(os.environ, LA_FORCE_SWEEPS="1"), self.assertRaises(RuntimeError):
            self.check(lambda: {})
        self.assertEqual(self.check(lambda: {"one": 2}), {"one": 2})
        self.assertFalse(self.evidence["example"]["reused"])

    def test_vector_scope(self):
        for file in ("cases.bin", "marks.bin", "pages.bin", "maps.bin", "layout.rs"):
            (self.out/file).write_bytes(b"fixture")
        def execute(wire, cases, folder, source, stop):
            self.assertIn(folder.name, {"mutant-0", "mutant-1"})
            self.assertFalse(stop.is_set())
            self.assertTrue(all(source.count(old)==1 for _,old,new in cases))
            return {name: 1 for name, old, new in cases}

        def misses():
            results = mutate.mutations(self.out/"cases.bin", self.evidence)
            self.assertEqual(len(results), sum(map(len, (mutate.seeds, mutate.maps,
                                                        mutate.directory, mutate.private))))
            return {k for k, v in self.evidence.items() if not v["reused"]}

        with patch.object(mutate, "check_cases", execute):
            self.assertEqual(misses(), {"core", "private", "directory", "maps"})
            self.assertEqual(misses(), set())
            (self.out/"maps.bin").write_bytes(b"new")
            self.assertEqual(misses(), {"maps"})
            (self.out/"pages.bin").write_bytes(b"new")
            self.assertEqual(misses(), {"directory", "maps"})
            (self.out/"marks.bin").write_bytes(b"new")
            self.assertEqual(misses(), {"core", "directory", "maps"})

    def test_typed_repeats_the_control_and_compares_stock(self):
        from subprocess import CompletedProcess
        wire = self.out/"typed.bin"
        stock = bytes(40)
        wire.write_bytes(stock)
        control = CompletedProcess([], 0, '{"stock_rows": 1}', "")
        refused = CompletedProcess([], 1, "", "AssertionError")
        attempts = [control, *([refused]*len(typed.SEEDS)), control]
        with patch.multiple(typed, run=lambda *a, **k: None, rust=lambda: [], build=lambda *a: None), \
             patch.object(typed.subprocess, "check_output", return_value=stock), \
             patch.object(typed.subprocess, "run", side_effect=attempts) as replay:
            first = typed.check()
            second = typed.check()
            self.assertEqual(second["mutations"], first["mutations"])
            self.assertTrue(second["sweeps"]["typed"]["reused"])
            self.assertEqual(replay.call_count, len(typed.SEEDS)+2)
            wire.write_bytes(b"mismatch")
            with self.assertRaises(AssertionError):
                typed.check()

    def test_roots_keeps_native_and_wasm_controls(self):
        (self.out/"joined.lsrk").write_text("compare: src[0]!=0\npadding=la_root_sides(src:, i: 11)")
        data = bytes(roots.STRIDE)
        (self.out/"roots.bin").write_bytes(data)
        arms = ["native-o3", "native-asan-ubsan", "pilot"]
        control = dict(ok=True, arms=arms, passed=1, failed=0)
        refused = dict(ok=False, arms=arms, passed=1, failed=1)
        with patch.object(roots, "laser_test", side_effect=[control, refused, refused, control]) as test, \
             patch.object(roots, "run") as wasm:
            first = roots.check(data, "fixture")
            second = roots.check(data, "fixture")
            self.assertEqual(second["mutations"], first["mutations"])
            self.assertTrue(second["sweeps"]["roots"]["reused"])
            self.assertEqual(test.call_count, 4)
            self.assertEqual(wasm.call_count, 2)

    def test_shared_faults_track_the_exact_program_and_siblings(self):
        source = 'from "a.lsrk" import a\nfn test_one() -> bool:\n\treturn false\n'
        (self.out/"a.lsrk").write_text('from "b.lsrk" import b\n')
        leaf = self.out/"b.lsrk"
        leaf.write_text("first")
        witness = {"one": "test_one"}
        failure = dict(test="test_one", pilot="Ok(0)", o3_success=True, checked_success=True)
        report = dict(passed=1, failed=1, fuel_exhausted=0, failures=[failure])

        def check(program):
            return seams.check_substitutions(self.out, program, ["control"], witness, self.evidence)

        with patch.object(seams, "laser_test", return_value=report) as test:
            self.assertEqual(check(source), ["one"])
            self.assertFalse(self.evidence["shared"]["reused"])
            self.assertEqual(check(source), ["one"])
            self.assertTrue(self.evidence["shared"]["reused"])
            leaf.write_text("second")
            check(source)
            check(source + "// another generated case")
            self.assertEqual(test.call_count, 3)
            test.assert_called_with(self.out/"substitutions.lsrk", expect_failure=True)

    def test_shared_faults_reject_wrong_failure_and_traps(self):
        failure = dict(test="test_one", pilot="Ok(0)", o3_success=True, checked_success=True)
        for change in (dict(test="other"), dict(pilot="trap"), dict(o3_success=False),
                       dict(checked_success=False)):
            report = dict(passed=1, failed=1, fuel_exhausted=0, failures=[{**failure, **change}])
            with patch.object(seams, "laser_test", return_value=report), self.assertRaises(AssertionError):
                seams.check_substitutions(self.out, "source", ["control"], {"one": "test_one"}, self.evidence)
            self.assertFalse((self.out/"sweeps/shared.json").exists())

    def test_session_keeps_controls_and_tracks_nested_imports(self):
        (self.out/"a.lsrk").write_text('from "b.lsrk" import b\n')
        leaf = self.out/"b.lsrk"
        leaf.write_text("first")
        source = 'from "a.lsrk" import a\nfn test_la_session_x() -> bool:\n\treturn true'
        names = ["test_la_session_x", "test_la_session_y"]
        source += "\nfn test_la_session_y() -> bool:\n\treturn false"
        calls = []
        def test(path, expect_failure=False):
            calls.append(expect_failure)
            return dict(ok=not expect_failure, passed=2-int(expect_failure),
                        failed=int(expect_failure), arms=["native-o3", "native-asan-ubsan", "pilot"])

        with patch.multiple(session, focused=lambda: (source, names), private_names=lambda: names,
                            SEEDS=self.cases, laser_test=test, build=lambda *a: None), \
             patch.object(session, "run") as wasm:
            session.check()
            session.check()
            leaf.write_text("second")
            session.check()
            self.assertEqual(wasm.call_count, 3)
        self.assertEqual(calls, [False, True, False, False, True])


if __name__ == "__main__":
    unittest.main()
