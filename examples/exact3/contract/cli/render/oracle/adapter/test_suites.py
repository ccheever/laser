"""Small regression tests for the stock comparison, without a Cargo build."""
import unittest

from suites import compare, outcomes, regressed, test_failure as cargo_failure


class StockComparison(unittest.TestCase):
    def test_target_matters(self):
        same = {'lib::a':'ok', 'it::a':'FAILED', 'it::b':'aborted'}
        self.assertFalse(regressed(compare(same,same)))
        self.assertFalse(regressed(compare(same,same | {'it::a':'ok'})))
        for changed in (same | {'lib::a':'FAILED','it::a':'ok'},
                        same | {'it::b':'FAILED'}, same | {'lib::a':'ignored'},
                        same | {'lib::new':'ok'}, {'it::a':'FAILED','it::b':'aborted'}):
            self.assertTrue(regressed(compare(same,changed)))

    def test_incomplete(self):
        text = '     Running tests/foo.rs (bin)\nrunning 2 tests\ntest a ... ok\ntest result: ok.\n'
        with self.assertRaises(AssertionError):
            outcomes(text)
        with self.assertRaises(AssertionError):
            outcomes(text.replace('test a ... ok\n','test a ... ok\ntest a ... ok\n'))

    def test_build_error(self):
        failed = 'test a ... FAILED\nerror: test failed, to rerun pass --test it\n'
        self.assertTrue(cargo_failure(101,failed))
        self.assertFalse(cargo_failure(1,failed))
        self.assertFalse(cargo_failure(101,failed+'error: could not compile\n'))
        self.assertFalse(cargo_failure(101,failed.replace('FAILED','ok')))


if __name__=='__main__':
    unittest.main()
