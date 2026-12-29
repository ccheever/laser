"""Check that dividing a fixed question neither removes nor invents failures."""
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import study


SOURCE = Path(__file__).resolve().with_name("cases.lsr")


class Controls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        study.laser.begin()
        cls.text = study.generate(SOURCE, "route")

    def divided(self, text, count):
        report = study.study(text, seconds=5, control=True)
        rows = report["rows"]
        self.assertEqual([r["arm"] for r in rows], [0, 1, 2])
        self.assertEqual(len(report["whole"]["failed"]), count)
        self.assertEqual(set(report["whole"]["failed"]), set().union(*(r["failed"] for r in rows)))
        return [set(r["failed"]) for r in rows]

    def test_control(self):
        self.divided(study.generate(SOURCE, "steady"), 0)
        # First opcode is 0. The failure is reached on the turn with opcode 1.
        first, second, other = self.divided(study.generate(SOURCE, "changing"), 1)
        self.assertTrue(second and not first and not other)

    def test_explicit_default_and_outside(self):
        rows = self.divided(self.text, 4)
        for row in rows:
            self.assertEqual(len(row), 2)
        self.assertEqual(len(set.intersection(*rows)), 1)

    def test_cover_and_revisit(self):
        parts = study.Cases(self.text)
        self.assertEqual(parts.keys, [1, 254, None])
        # Exercise the inserted guards with every first and second opcode. Returning
        # instead of pruning makes any overlap or missing path observable in native C.
        lines = ["#include <stdbool.h>", "#define __CPROVER_assume(x) do {if (!(x)) return -1;} while (0)",
                 "typedef unsigned char u8;"]
        for i in range(3):
            code = parts.restrict(i)
            guards = [x.split(": ", 1)[1] for x in code.splitlines()
                      if x.startswith(("    case ", "    default:")) and study.SEEN in x]
            self.assertEqual(len(guards), 3)
            lines += [f"int path{i}(int a, int b) {{ bool {study.SEEN}=0; int result=0;",
                      "for(int n=0;n<2;n++) switch(n? b:a){",
                      f"case 1: {guards[0]} result=result*10+1; break;",
                      f"case 254: {guards[1]} result=result*10+2; break;",
                      f"default: {guards[2]} result=result*10+3; break;",
                      "} return result; }"]
        lines += ["int arm(int n) {return n==1 ? 1 : n==254 ? 2 : 3;}",
                  "int main(void){ for(int a=0;a<256;a++) for(int b=0;b<256;b++){",
                  "int r[3]={path0(a,b),path1(a,b),path2(a,b)};",
                  "for(int i=0;i<3;i++) if(r[i]!=(i+1==arm(a) ? 10*arm(a)+arm(b) : -1)) return 1;",
                  "} return 0;}"]
        with tempfile.TemporaryDirectory() as folder:
            exe = Path(folder) / "pair"
            subprocess.run(["clang", "-std=c11", "-x", "c", "-", "-o", exe],
                           check=True, input="\n".join(lines), text=True)
            subprocess.run([exe], check=True)

    def test_two_calls(self):
        # A local automatic flag would cut both calls to the same label,
        # losing the counterexample where exactly one argument is zero.
        text = "typedef _Bool bool; typedef unsigned char u8; u8 nondet_u8(void);\n" + study.stops.LOUD + """
static int zero(u8 value) {
    int ans;
    switch (value) {
    case ((u8)0ull):
    {
        ans = 1;
    } break;
    default:
    {
        ans = 0;
    } break;
    }
    return ans;
}
void question(void) {
    int a = zero(nondet_u8());
    int b = zero(nondet_u8());
    __CPROVER_assert(a == b, "same zero status");
}
"""
        report = study.study(text, seconds=5, control=True)
        self.assertEqual(report["whole"]["failed"], [0])
        self.assertEqual([r["failed"] for r in report["rows"]], [[0], [0]])
        self.assertEqual(report["comparison"], "all cases answered")

    def test_lost_control_failure(self):
        whole = dict(status="open", failed=[0])
        empty = dict(status="answered", failed=[])
        with patch.object(study, "prover", return_value={"x": "check"}), \
                patch.object(study, "solve", side_effect=[whole, empty, empty, empty]):
            report = study.study(self.text, control=True)
        self.assertEqual(report["comparison"], "invalid")

    def test_unrecognized(self):
        for old, new in (("case ((u8)1ull):", ""), ("254ull):", "1ull):"), ("default:", ""),
                         ("case ((u8)1ull):", "case ((u8)3ull): case ((u8)1ull):"),
                         ("} break;", "}"), ("switch (p_op)", "switch (p_op) { switch (p_op) {} }")):
            bad = self.text.replace(old, new)
            self.assertNotEqual(bad, self.text)
            with self.assertRaises(ValueError):
                study.Cases(bad)
        with self.assertRaises(ValueError):
            study.Cases(self.text).restrict(3)

    def test_one_bad_arm(self):
        name = "private_dispatch.assertion.1"

        def fake(text, seconds, listing=False):
            if listing:
                return {name: "obligation"}
            # The default copy has an unrestricted default label.
            invalid = "default: " + study.SEEN in text
            status = "UNKNOWN" if invalid else "FAILURE"
            return [dict(property=name, description="obligation", status=status)], "failure", 10

        with patch.object(study, "prover", fake):
            report = study.study(self.text, control=True)
        self.assertEqual(report["comparison"], "invalid")
        self.assertEqual([r["status"] for r in report["rows"]], ["open", "open", "invalid"])
        self.assertEqual(report["whole"]["failed"], [0])
        self.assertNotIn(name, str(report))

    def test_bad_json(self):
        # A syntactically valid JSON value need not be a solver report.
        for bad in ("{}", "[1]", "null", "[{}]", "[", '[{"result": [null]}, {"cProverStatus": "success"}]'):
            reply = subprocess.CompletedProcess([], 0, bad)
            with patch.object(study.stops, "run", return_value=reply):
                self.assertEqual(study.solve("unused", {"key": "check"}, 5)["status"], "invalid")

    def test_reject_ambiguous_reports(self):
        for response in ('[{"result":[{"property":"key","description":"check","status":"UNKNOWN","status":"SUCCESS"}]},'
                         '{"cProverStatus":"success"}]',
                         '[{"result":[],"result":[{"property":"key","description":"check","status":"SUCCESS"}]},'
                         '{"cProverStatus":"success"}]',
                         '[{"result": [null]}]', '[{"result": []},null]', '[{"extra":NaN}]'):
            with patch.object(study.stops, "run", return_value=subprocess.CompletedProcess([], 0, response)):
                self.assertEqual(study.solve("unused", {"key": "check"}, 5)["status"], "invalid")
        for response in ('[null]', '[{"properties":[{"name":true,"description":"ok"}]}]',
                         '[{"properties":[{"name":"private_function","description":2}]}]'):
            with patch.object(study.stops, "run", return_value=subprocess.CompletedProcess([], 0, response)):
                report = study.study(self.text)
                self.assertEqual(report["comparison"], "invalid")
                self.assertNotIn("private_function", str(report))

    def test_unknown_solver_output(self):
        ref = {"x": "a"}
        row = dict(property="x", description="a", status="SUCCESS")
        for rows in ([], [row, row], [dict(row, status="UNKNOWN")], [dict(row, description="b")]):
            with self.assertRaises(ValueError):
                study.classify(ref, rows, "success", 0)
        with self.assertRaises(ValueError):
            study.classify(ref, [row], "failure", 10)


if __name__ == "__main__":
    unittest.main()
