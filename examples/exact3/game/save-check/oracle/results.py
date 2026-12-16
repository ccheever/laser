"""Recognize complete libtest runs. Cargo may keep building after a failed target."""
import re


def suite(output, code):
    counts = re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", output, re.M)
    errors = re.findall(r"^error(?:\[\w+\])?: .*", output, re.M)
    if not counts or any(not re.match(r"error: (?:test failed, to rerun pass |doctest failed, to rerun pass |\d+ targets? failed:$)", line) for line in errors):
        raise ValueError("Cargo build or test runner failed")
    passed, failed, ignored = (sum(int(row[i]) for row in counts) for i in range(1, 4))
    # Keep duplicate names distinct across test targets. Markers from a
    # successful FFI call can occur between the test name and its result.
    text = re.sub(r"@done=\w+\n", "", output)
    names = []
    target = ""
    for line in text.splitlines():
        heading = re.match(r"^\s*(?:Running (.+) \(.*\)|Doc-tests (\S+))$", line)
        if heading:
            target = heading[1] or heading[2]
        case = re.match(r"^test (.+?) \.\.\. FAILED$", line)
        if case:
            names.append(target + "::" + case[1])
    if (len(names) != failed or code != (101 if failed else 0)
            or any((status == "FAILED") != bool(int(n)) for status, _, n, _ in counts)
            or (errors and not failed)):
        raise ValueError("incomplete or inconsistent Cargo test results")
    return dict(passed=passed, failed=failed, ignored=ignored, failures=sorted(names))


def parity(stock, port):
    return all(stock[key] == port[key] for key in ("passed", "failed", "ignored", "failures"))


def regression():
    ok = "test result: ok. 1 passed; 0 failed; 0 ignored;\n"
    failure = ("test a ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored;\n"
               "error: test failed, to rerun pass `--test a`\n")
    expected = suite(ok + failure, 101)
    assert parity(expected, suite(failure + ok, 101))
    assert not parity(expected, suite(ok + failure.replace("test a ", "test b "), 101))
    metal = "error: failed to run custom build command for exact-gpu-metal\nxcrun metal exit status 72\n"
    for text, status in [(metal, 101), (ok + metal, 101), (failure + metal, 101),
                         ("", 0), (ok, 101), (failure, -6), (failure, 0)]:
        try:
            suite(text, status)
        except ValueError:
            continue
        raise AssertionError((text, status))
