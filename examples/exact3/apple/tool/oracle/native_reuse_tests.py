"""The fast path accepts only matching, successful native reports."""
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from native_report_tests import report
import native_reuse


class ReuseTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.work = self.root / "next"
        self.work.mkdir()
        self.log = self.root / "shared" / "probe" / "native.log"
        self.log.parent.mkdir(parents=True)
        self.log.write_text(json.dumps(report()))
        self.hashes = {"a.lsrk": "abc"}
        self.record = dict(files=self.hashes, native_key="key", native=1, wasm=1,
                           native_sha256=hashlib.sha256(self.log.read_bytes()).hexdigest())
        self.results = dict(failures=[], joined_wasm={"calls": 5},
                            shared_interfaces={"probe": self.record})

    def restore(self, entry="a.lsrk", key="key", hashes=None):
        (self.root / "joined-targets.json").write_text(json.dumps(self.results))
        prior = native_reuse.open_targets(self.root)
        return native_reuse.restore(prior, self.work, "probe", entry, 1, key, hashes or self.hashes)

    def test_copy_and_opt_out(self):
        self.assertEqual(native_reuse.open_targets(""), {})
        self.assertIsNone(native_reuse.open_targets(None))
        self.assertTrue(self.restore())
        self.assertEqual((self.work / "native.log").read_bytes(), self.log.read_bytes())

    def test_key_tracks_source_and_toolchain(self):
        root = Path(__file__).resolve().parents[1]
        def key(env, pin, files):
            return native_reuse.key(root, env, pin, files, "a.lsrk")
        baseline = key({}, {}, self.hashes)
        self.assertNotEqual(baseline, key({"SDKROOT": "changed"}, {}, self.hashes))
        self.assertNotEqual(baseline, key({}, {"compiler_pin": "other"}, self.hashes))
        self.assertNotEqual(baseline, key({}, {}, {"a.lsrk": "edited"}))
        self.assertFalse(self.restore(key="other"))
        self.assertFalse(self.restore(hashes={"a.lsrk": "edited"}))
        self.assertFalse((self.work / "native.log").exists())

    def test_reject_corruption_and_wrong_entry(self):
        with self.assertRaises(ValueError):
            self.restore(entry="unrelated.lsrk")
        self.log.write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.restore()

    def test_reject_unsuccessful_targets(self):
        self.results["failures"] = ["joined"]
        with self.assertRaises(ValueError):
            self.restore()
        self.results["failures"] = []
        self.record["wasm"] = 0
        with self.assertRaises(ValueError):
            self.restore()

    def test_recheck_parity_even_for_matching_digest(self):
        outcome = report()
        outcome["arms"] = ["pilot"]
        self.log.write_text(json.dumps(outcome))
        self.record["native_sha256"] = hashlib.sha256(self.log.read_bytes()).hexdigest()
        with self.assertRaises(ValueError):
            self.restore()


if __name__ == "__main__":
    unittest.main()
