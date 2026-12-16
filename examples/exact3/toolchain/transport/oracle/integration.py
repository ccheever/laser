"""Use the lead's combined sources, binding controls and unmodified Cargo tests."""
from collections import Counter
import os
import re


def joined(root, target, report, run, sha):
    work = target / 'xtc'
    os.environ.setdefault('XTC_SESSION_TMP', str(target.parent))
    third = report['rungs']['3']
    third['status'] = 'failed'
    output = run(3, ['./check.sh', 'integration'], directory=root)
    third['source_sha256'] = sha((work / 'xtc.lsrk').read_bytes())
    implementations = '\n'.join(p.read_text() for p in (root / 'transport').glob('*.lsrk'))
    exports = set(re.findall(r'@export_abi\s+pub fn (xtc_\w+)\(', implementations))
    for crate in ('exact-toolchain', 'exact-cli'):
        log = (work / (crate + '.log')).read_text(errors='replace')
        counts = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored', log)
        passed, failed, ignored = map(sum, zip(*(map(int, c) for c in counts)))
        assert passed and not failed
        symbols = Counter()
        fingerprints = set()
        for line in (work / (crate + '.symbols')).read_text().splitlines():
            fingerprint, symbol = line.split()
            fingerprints.add(fingerprint)
            if symbol in exports:
                symbols[symbol] += 1
        assert len(fingerprints) == 1
        third[crate] = dict(passed=passed, failed=failed, ignored=ignored,
                            artifact_sha256=fingerprints.pop(), transport_calls=dict(sorted(symbols.items())))
        if crate == 'exact-toolchain':
            assert exports == set(symbols), exports - symbols.keys()
            fetch = (work / (crate + '.fetch.symbols')).read_text().splitlines()
            third['fetch_test'] = dict(sorted(Counter(fetch).items()))
        print(crate, passed, 'passed,', sum(symbols.values()), 'transport calls',flush=True)
    assert third['exact-toolchain']['artifact_sha256'] == third['exact-cli']['artifact_sha256']
    third['status'] = 'joined Unix overlay with residual Rust bodies'
