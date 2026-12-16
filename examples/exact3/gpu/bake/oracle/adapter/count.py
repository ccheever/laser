import os
import re
from pathlib import Path


def results():
    directory = Path(os.environ["S"])
    report = {}
    names = ["exact-gpu-bake", "exact-gpu-painter", "painter-sweeps", "portable-dxil"]
    if os.uname().sysname == "Darwin":
        names.extend(["compiler","metal-hostile"])
    for name in names:
        log = (directory / (name + ".log")).read_text()
        stock = (directory / ("stock-" + name + ".log")).read_text()
        cases = r"^test (\S+(?: - should panic)?) \.\.\. (ok|ignored|FAILED)"
        observed = sorted(re.findall(cases, log, re.M))
        assert observed == sorted(re.findall(cases, stock, re.M)), name
        for content in (stock, log):
            groups = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", content)
            assert groups, name
            passed, failed, ignored = [sum(map(int, column)) for column in zip(*groups)]
            assert passed > 0 and passed + failed + ignored == len(observed)
            assert [passed, failed, ignored] == [
                sum(v == k for _, v in observed) for k in ("ok", "FAILED", "ignored")]
        report[name] = dict(passed=passed, ignored=ignored,
                            failures=[key for key, v in observed if v == "FAILED"])
    return dict(command="bash oracle/adapter/run.sh", mixed=True,
                stock_names_and_outcomes_match=True, tests=report)
