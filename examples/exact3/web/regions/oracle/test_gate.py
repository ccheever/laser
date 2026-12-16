"""Exercise the regression gate with equal totals but different failures."""
import unittest
import integrate


class Comparison(unittest.TestCase):
    def setUp(self):
        passed=dict(code=0,command="test",suites=1,passed=1,failed=0,ignored=0)
        failed=dict(passed,code=101,failed=1,failed_tests=["first"])
        self.stock={"web":failed}
        self.adapter=dict(web=failed.copy(),scoped=passed,adapter_observations=passed,loading=passed)

    def test_existing_failure_and_regression(self):
        self.assertEqual(integrate.differences(self.stock,self.adapter),[])
        self.adapter["web"]["failed_tests"]=["second"]
        self.assertIn("web differs in failed_tests",integrate.differences(self.stock,self.adapter))

    def test_incomplete_output_does_not_match_itself(self):
        self.stock["web"]["failed_tests"]=[]
        self.adapter["web"]["failed_tests"]=[]
        self.assertTrue(integrate.differences(self.stock,self.adapter))

    def test_empty_and_no_build(self):
        for fields in (dict(suites=0),dict(passed=0,failed=0,code=0,failed_tests=[]),
                       dict(passed=0,failed=0,code=101,failed_tests=[])):
            self.stock["web"].update(fields)
            self.adapter["web"].update(fields)
            self.assertTrue(integrate.differences(self.stock,self.adapter))

    def test_controls_are_required(self):
        for key in ("scoped","adapter_observations","loading"):
            self.assertIn(key+" failed",integrate.differences(self.stock,dict(self.adapter,**{key:self.stock["web"]})))

    def test_shared_shop_failure_cannot_kill_a_seed(self):
        from types import SimpleNamespace
        from bypass import scope_summary,new_failures
        name="regions::data_split::tests::shop_splits_into_authenticated_modules_and_stays_compact"
        def report(names):
            return SimpleNamespace(returncode=101,stdout="running 26 tests\nfailures:\n"+
                "".join("    "+n+"\n" for n in names)+
                f"test result: FAILED. {25-len(names)} passed; {len(names)} failed; 1 ignored")
        run=report([name])
        base=scope_summary(run)
        self.stock["scoped"]=base
        self.adapter["scoped"]=scope_summary(run)
        self.assertEqual(integrate.differences(self.stock,self.adapter),[])
        self.assertEqual(new_failures(base,run),[])
        self.assertEqual(new_failures(base,report([name,"regions::added"])),["regions::added"])
        self.adapter["scoped"]=scope_summary(report(["regions::other"]))
        self.assertIn("scoped differs in failed_tests",integrate.differences(self.stock,self.adapter))

    def test_nested_browser_server(self):
        output="""     Running tests/browser_fixture.rs (fixture)

running 2 tests
test std_site ... ignored
test active ... FAILED
failures:

---- active stdout ----
running 1 test
test std_site ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 10 filtered out

failures:
    active

test result: FAILED. 0 passed; 1 failed; 1 ignored; 0 filtered out
   Doc-tests exact_static_web

running 1 test
test example ... ok
test result: ok. 1 passed; 0 failed; 0 ignored
"""
        self.assertEqual(integrate.summarize(output,"cargo",101),dict(
            command="cargo",code=101,suites=2,passed=1,failed=1,ignored=1,failed_tests=["active"]))
        with self.assertRaises(RuntimeError):
            integrate.summarize(output.split("failures:\n    active")[0],"cargo",101)

    def test_fixed_inventory(self):
        bindings=integrate.source_bindings()
        integrate.check_bindings(bindings)
        with self.assertRaisesRegex(RuntimeError,"web_regions_loader"):
            integrate.check_bindings(bindings-{"web_regions_loader"})


if __name__=="__main__":
    unittest.main()
