"""Regression tests for audit findings F2 and F4. No platform results are fabricated in evidence."""
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import controls
from controls import drivers, integration, targets


class TargetTests(unittest.TestCase):
    def test_linux_skips_only_the_apple_calls(self):
        with patch.dict(os.environ, CARGO_BUILD_TARGET="x86_64-unknown-linux-gnu"):
            target = targets.rust_os()
        self.assertEqual(target, "linux")
        with patch.object(drivers, "prepare", return_value=""), patch.object(
                drivers, "archive", return_value={}) as archive, patch.object(
                drivers, "survey", return_value={}) as survey, patch.object(
                controls, "both", return_value={}) as both, patch.object(
                drivers, "reference", side_effect=AssertionError), patch.object(
                drivers, "compile_five", side_effect=AssertionError), patch.object(
                integration, "test", side_effect=AssertionError):
            s2 = drivers.textarea(both, True, target)
            date = integration.date_picker(target)
        self.assertIn("skipped", s2["oracle"])
        self.assertIn("skipped", s2["swiftc"])
        self.assertIn("skipped", date)
        self.assertNotIn("generated_text", s2)
        both.assert_called_once()
        archive.assert_called_once_with("s2")
        survey.assert_called_once()

    def test_macos_selects_both(self):
        with patch.dict(os.environ, CARGO_BUILD_TARGET="aarch64-apple-darwin"):
            target = targets.rust_os()
        self.assertEqual(target, "macos")
        for name in ("s2_textarea", "date_picker"):
            self.assertNotIn("skipped", targets.mac_suite(name, target))
        with patch.object(integration, "test", return_value={}) as invoke:
            integration.date_picker(target)
            invoke.assert_called_once_with("date.log", target=("--test", "date_picker"))


class ComparisonTests(unittest.TestCase):
    def setUp(self):
        self.names = [
            "build::catalogue::publication_tests::changed_input_refuses_only_the_unverified_archive_and_catalogue",
            "build::catalogue::tests::catalogue_miss_rebuilds_a_changed_source_with_an_old_timestamp",
            integration.ratchet,
        ]
        self.run_data = dict(command="cargo test --lib", exit=101, passed=408, failed=3,
                             suites=1, ignored=43, filtered=1, failures=self.names, output=["Swift has ..."])

    def test_host_failures_match_in_any_order(self):
        self.assertTrue(integration.matches_stock(self.run_data, dict(
            self.run_data, failures=self.names[::-1])))
        clean = dict(self.run_data, failures=[], failed=0, exit=0, output=[])
        self.assertTrue(integration.matches_stock(clean, clean))

    def test_drift_and_incomplete_suites_fail(self):
        for change in (dict(failures=[*self.names[:2], "other"]), dict(failures=self.names[:2]),
                       dict(suites=0), dict(exit=0), dict(passed=0), dict(filtered=2),
                       dict(command="different filter"), dict(output=["different diagnostic"])):
            with self.subTest(change=change):
                self.assertFalse(integration.matches_stock(self.run_data, dict(self.run_data, **change)))
        empty = dict(self.run_data, failures=[], failed=0, suites=0, passed=0)
        self.assertFalse(integration.matches_stock(empty, empty))

    def test_outer_failure_list_ignores_nested_cargo(self):
        with tempfile.TemporaryDirectory(dir=integration.work) as tmp:
            folder = Path(tmp)
            (folder / "nested.log").write_text(
                "test inner ... FAILED\nfailures:\n    inner\n\ntest result: FAILED. 0 passed\n"
                "Swift has ...\n\nfailures:\n" + "".join(f"    {n}\n" for n in self.names)
                + "\ntest result: FAILED. 408 passed; 3 failed; 43 ignored; 0 measured; 1 filtered out\n")
            with patch.object(integration, "work", folder), patch.object(
                    integration.overlay, "test", return_value=dict(self.run_data, failures=["inner"])):
                actual = integration.test("nested.log")
            self.assertEqual(actual["failures"], sorted(self.names))


if __name__ == "__main__":
    unittest.main()
