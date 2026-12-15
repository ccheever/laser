"""Exercise both kinds of child emitted by the session test fixtures."""
from counts import totals

if __name__=="__main__":
    result=totals("""
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 15 filtered out;
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
test named_host ... FAILED
failures:
test named_host ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 28 filtered out;
test result: FAILED. 18 passed; 1 failed; 10 ignored; 0 measured; 0 filtered out;
""")
    assert result==dict(passed=34,failed=1,ignored=10,cases_failed=["named_host"],
                        nested=dict(passed=1,failed=1,ignored=0,cases_failed=["named_host"]))
    print("Passing and failing libtest children counted separately")
