"""Test the distinction between a failed assertion and a rejected entry."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from subprocess import CompletedProcess

import native_report


def report():
    return dict(test_report_version=2, ok=True, passed=1, failed=0, entry_errors=0,
                arms=["native-o3","native-asan-ubsan","pilot"],
                entries=[dict(path="a.lsrk", status="complete", error=None,
                              tests=[dict(name="test_at_probe", status="passed")])])


class ReportTests(unittest.TestCase):
    def test_complete(self):
        self.assertEqual(native_report.validate(report(), 0, "a.lsrk", 1), 1)

    def test_bad_entries(self):
        for key, value in (("ok", False), ("arms", ["pilot"]), ("entry_errors", 1),
                           ("passed", 0), ("test_report_version", 1), ("entries", [])):
            with self.subTest(key=key), self.assertRaises(ValueError):
                native_report.validate({**report(), key: value}, 0, "a.lsrk", 1)
        for path, count, code in (("b.lsrk",1,0), ("a.lsrk",2,0), ("a.lsrk",1,1)):
            with self.subTest(path=path,count=count,code=code), self.assertRaises(ValueError):
                native_report.validate(report(), code, path, count)

    def test_only_failed_tests_reject_a_seed(self):
        data=report()
        data.update(ok=False, passed=0, failed=1)
        data["entries"][0]["tests"][0]["status"]="failed"
        self.assertEqual(native_report.validate(data, 1, "a.lsrk", seed="test_at_"), 1)
        for status in ("rejected", "invalidated"):
            with self.assertRaises(ValueError):
                data["entries"][0]["status"]=status
                native_report.validate(data, 1, "a.lsrk", seed="test_at_")

    def test_invalidation(self):
        invalid=report()
        invalid["entries"][0]["status"]="invalidated"
        first=CompletedProcess([], 1, json.dumps(invalid), "")
        for second in [first, CompletedProcess([], 0, json.dumps(report()), "")]:
            with tempfile.TemporaryDirectory() as folder, patch("native_report.subprocess.run",
                    side_effect=[first, second]) as invoke:
                if second is first:
                    with self.assertRaises(ValueError):
                        native_report.run(folder, {"LASER":"laser"}, "a.lsrk")
                else:
                    self.assertEqual(native_report.run(folder, {"LASER":"laser"}, "a.lsrk"), 1)
                self.assertEqual(invoke.call_count, 2)
                self.assertTrue((Path(folder)/"native.log.invalidated").is_file())


if __name__=="__main__":
    unittest.main()
