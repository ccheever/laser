import os
import re
from pathlib import Path


def results():
    directory = Path(os.environ["S"])
    report = {}
    names = ["exact-gpu-bake", "exact-gpu-painter", "painter-sweeps"]
    if os.uname().sysname == "Darwin":
        names.append("compiler")
    for name in names:
        log = (directory / (name + ".log")).read_text()
        stock = (directory / ("stock-" + name + ".log")).read_text()
        cases = r"^test (\S+(?: - should panic)?) \.\.\. (ok|ignored)"
        observed = sorted(re.findall(cases, log, re.M))
        assert observed == sorted(re.findall(cases, stock, re.M)), name
        groups = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", log)
        assert groups and "test result: FAILED" not in log
        passed, ignored = map(sum, zip(*[(int(a), int(b)) for a, b in groups]))
        assert passed > 0 and passed + ignored == len(observed)
        report[name] = dict(passed=passed, ignored=ignored)
    return dict(command="bash oracle/adapter/run.sh", mixed=True,
                stock_names_and_outcomes_match=True, tests=report)
