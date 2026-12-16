"""Use the lead's combined sources, binding controls and unmodified Cargo tests."""
from collections import Counter
import os
import re


def joined(root, target, report, run, sha):
    work = target / 'xtc'
    os.environ.setdefault('XTC_SESSION_TMP', str(target.parent))
    third = report['rungs']['3']
    third['status'] = 'failed'
    report['rungs']['2']['passed'] = True
    # Keep both Cargo outcomes even when the dependent fails. The lead
    # launcher exits nonzero for a failed binding audit as well.
    try:
        output = run(3, ['./check.sh', 'integration'], directory=root)
    except RuntimeError as failure:
        output = str(failure)
    command_result = third['commands'][-1]
    command_result.update(command='cd $CRATE && ./check.sh integration', output=output[-1800:])
    print(output[-1800:], flush=True)
    third['source_sha256'] = sha((work / 'xtc.lsrk').read_bytes())
    implementations = '\n'.join(p.read_text() for p in (root / 'transport').glob('*.lsrk'))
    exports = set(re.findall(r'@export_abi\s+pub fn (xtc_\w+)\(', implementations))
    for crate in ('exact-toolchain', 'exact-cli'):
        command = 'cargo test --offline --locked --no-fail-fast -p ' + crate
        if command not in output:
            raise RuntimeError('missing joined result for ' + crate + '\n' + output[-1400:])
        log = (work / (crate + '.log')).read_text(errors='replace')
        counts = re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored', log)
        passed, failed, ignored = (sum(int(row[i]) for row in counts) for i in range(3))
        symbols = Counter()
        fingerprints = set()
        for line in (work / (crate + '.symbols')).read_text().splitlines():
            fingerprint, symbol = line.split()
            fingerprints.add(fingerprint)
            if symbol in exports:
                symbols[symbol] += 1
        item = third[crate] = dict(command=command, passed=passed, failed=failed, ignored=ignored,
                                   artifacts=sorted(fingerprints), transport_calls=dict(sorted(symbols.items())))
        if failed or not passed:
            item['failures'] = re.findall(r'^test .*? \.\.\. FAILED$', log, re.M)
            item['output'] = re.findall(r'^---- .*? stdout ----\n(.*?)(?=^---- |^failures:|^test result:)',log,re.M|re.S)
            if not item['output']:
                item['output'] = [log[-1500:]]
        if crate == 'exact-toolchain':
            item['unreached'] = sorted(exports - symbols.keys())
            fetch = (work / (crate + '.fetch.symbols')).read_text().splitlines()
            third['fetch_test'] = dict(sorted(Counter(fetch).items()))
        print(crate, passed, 'passed,', failed, 'failed,', sum(symbols.values()), 'transport calls',flush=True)
    if command_result['exit']:
        raise RuntimeError('joined check failed, see rung 3 for the Cargo outcomes')
    assert not third['exact-toolchain']['unreached']
    for item in (third['exact-toolchain'], third['exact-cli']):
        assert item['passed'] and not item['failed'] and item['transport_calls']
        assert len(item['artifacts']) == 1
    assert third['exact-toolchain']['artifacts'] == third['exact-cli']['artifacts']
    third['status'] = 'joined Unix overlay with residual Rust bodies'
