"""Account for every binary, preserve actual failed assertions on either side."""
import re

def counts(log):
    results=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    failed=re.findall(r'^test (.*?) \.\.\. FAILED$',log,re.M)
    totals=list(map(sum,zip(*(map(int,row) for row in results))))
    return dict(binaries=len(results),counts=totals,failures=failed)

def failures(log):
    details=re.findall(r'(?ms)^---- .*? stdout ----\n.*?(?=^---- .*? stdout ----|^failures:|\Z)',log)
    return re.sub(r'\(\d+\) panicked','panicked','\n'.join(details))
