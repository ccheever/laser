"""Summarize the outer Rust test runners, including their failures."""
import re

RESULT = re.compile(r"(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored")


def summarize(text):
    # For example, dimensions_from_the_schema starts itself with --exact.
    # Its inner test result is already counted by the surrounding harness.
    totals = [0, 0, 0]
    failures = []
    targets = 0
    for part in re.split(r"(?m)^ +(?:Running |Doc-tests )", text):
        hits = list(RESULT.finditer(part))
        if not hits:
            continue
        targets += 1
        result = hits[-1]
        counts = list(map(int, result.groups()))
        totals = [a+b for a, b in zip(totals, counts)]
        if counts[1]:
            final = part[:result.start()].rsplit("\nfailures:\n", 1)[-1]
            names = re.findall(r"(?m)^    (\S+)\s*$", final)
            if len(names) != counts[1]:
                names = re.findall(r"(?m)^test (.+?) \.\.\. FAILED$", part)
            failures.extend(names)
    return dict(targets=targets, passed=totals[0], failed=totals[1],
                ignored=totals[2], failures=sorted(failures))
