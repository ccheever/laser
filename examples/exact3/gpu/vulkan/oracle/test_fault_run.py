"""Check reuse and invalidation without seeding a fault or building Rust."""
import contextlib
import io
import json
import os
import unittest
from unittest.mock import patch

import fault_run as run


class FaultCacheTest(unittest.TestCase):
    def setUp(self):
        self.files = {"source": b"unit", "tests": b"fixed vectors", "prefix": b"vendor",
                      "wasm.cjs": b"runner"}
        self.cmds = run.commands("cat prefix unit.lsrk tests > mutated.lsrk && ")
        self.saved = dict(compiler="prior", files=run.inputs(self.files),
                          inputs_sha256=run.record("prior", self.files, self.cmds),
                          command=["kmutate", "--jobs", "2", "--max", "40",
                                   "--fast", self.cmds[0], "--run", self.cmds[1]],
                          seeded=40, refused=40, equivalent=[])

    def test_input_changes(self):
        self.assertTrue(run.matches("example", self.saved, self.files, self.cmds))
        for part in ("source", "tests", "prefix"):
            changed = {**self.files, part: b"different"}
            self.assertFalse(run.matches("example", self.saved, changed, self.cmds))
        with self.assertRaises(ValueError):
            run.matches("example", self.saved, {**self.files, "wasm.cjs": b"new"}, self.cmds)

    def test_pin_and_limits(self):
        for edit in (dict(compiler="other"), dict(refused=39),
                     dict(command=["--max","41","--jobs","2"])):
            with self.assertRaises(ValueError):
                run.matches("example", {**self.saved, **edit}, self.files, self.cmds)
        output = io.StringIO()
        with patch.dict(os.environ, K_PIN="current"), contextlib.redirect_stdout(output):
            run.reuse("example", self.saved)
        self.assertIn("archived prior", output.getvalue())

    def test_history(self):
        for key in json.loads((run.ROOT / "oracle/sweep-history.json").read_text()):
            entry = run.history(key)
            self.assertEqual(len(entry["compiler"]), 40)
            self.assertTrue(entry["files"])

    def test_clean_only_and_first_failure(self):
        # No Rust harness, generated inputs or tests from another module.
        fast, full = self.cmds
        self.assertIn("--target=wasm32 --dev", fast)
        self.assertIn("&& node wasm.cjs", fast)
        self.assertIn("test mutated.lsrk --json", full)
        self.assertNotIn("cargo", fast + full)
        result = {"seeded": 40, "refused": 39}
        run.add_counts(result, "the fast command refused 39; the whole command ran on the other 1")
        self.assertEqual((result["fast_refused"], result["full_runs"]), (39, 1))


if __name__ == "__main__":
    unittest.main()
