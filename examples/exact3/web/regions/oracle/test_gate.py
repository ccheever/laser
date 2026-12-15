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

    def test_fixed_inventory(self):
        bindings=integrate.source_bindings()
        integrate.check_bindings(bindings)
        with self.assertRaisesRegex(RuntimeError,"web_regions_loader"):
            integrate.check_bindings(bindings-{"web_regions_loader"})


if __name__=="__main__":
    unittest.main()
