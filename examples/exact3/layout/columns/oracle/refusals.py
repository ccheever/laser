"""Refuse the same input with the wrong diagnostic at each named exit."""
import json
from pathlib import Path
import re


def check_exits(run, s, laser, body):
    # The spanner detected by the intrinsic cursor has its own admission
    # mutation. All other diagnostics leave the layout pipeline as tags.
    tags = [i for i in range(100, 156) if i != 138]
    source = Path('oracle/refusals.lsrk').read_text()
    for tag in tags:
        source += f"""
fn test_lc_refuse_{tag}() -> u32:
\tfacets no_gc, fuel
\tlet outcome=lc_reject_case({tag})
\tif outcome!={tag}: return outcome+1
\treturn 0
"""
    # Every test has one expected result. Change the exit tags together
    # and require *every* individual test to become red.
    pattern = r'\breturn ('+'|'.join(map(str, tags))+r')(?=\n)'
    changed, sites = re.subn(pattern, 'return 199', body)
    measured = {}
    for mutate, text in [(False, body), (True, changed)]:
        path = 'wrong_reason.lsrk' if mutate else 'refusals.lsrk'
        (s/path).write_text(text+'\n'+source)
        result = json.loads(run(2, laser, 'test', path, '--json', fail=mutate))
        measured[mutate] = result['failed' if mutate else 'passed']
        assert measured[mutate] == len(tags)
        assert len(result['arms']) == 3
    return dict(tested=measured[False], rejected=measured[True], edited_sites=sites)
