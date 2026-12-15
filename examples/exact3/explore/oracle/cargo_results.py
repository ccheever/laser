"""Read one final libtest summary per Cargo target, including doctests."""
import re

def summaries(output):
    counts=[]
    for target in re.split(r'(?m)^ +(?:Running |Doc-tests )',output):
        # A failed subprocess test can print the entire inner libtest report.
        reports=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',target)
        if reports:
            counts.append(reports[-1])
    return counts
