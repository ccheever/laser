"""Match each unchanged driver test in the stock and K-linked Cargo logs."""
import hashlib
import re
from pathlib import Path
from integrate import outcomes


def observed(rust, candidate, original, adapted):
    result = {}
    before, after = outcomes(original), outcomes(adapted)
    for path, prefix in (("src/scope_tests.rs", "scope_tests::"), ("tests/pages.rs", "")):
        source = (rust / path).read_bytes()
        assert source == (candidate / path).read_bytes(), path
        tests = re.findall(r"(?m)^#\[test\]\nfn (\w+)\(", source.decode())
        assert tests and len(tests) == len(set(tests)) == source.count(b"#[test]"), path
        for function in tests:
            case = prefix + function
            for log in (before, after):
                matches = [status for name, status in log if name == case]
                assert matches == ["ok"], (case, matches)
        result[path] = dict(sha256=hashlib.sha256(source).hexdigest(), passed=len(tests), cases=tests)
        print("Replayed", path, len(tests))
    return result
