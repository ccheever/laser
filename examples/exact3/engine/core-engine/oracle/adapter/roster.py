"""Reconcile libtest output against the unmodified Rust library roster."""
import re
import subprocess


def compare(listing, output):
    names = set(re.findall(r'^(.+): test$', listing, re.M))
    assert names and len(names) == int(re.search(r'^(\d+) tests?,', listing, re.M)[1])
    matches = re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|ignored)\b', output, re.M)
    rows = dict(matches)
    total = re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored', output)
    assert total and len(matches) == len(rows) == int(total[1]) + int(total[2])
    missing = names - rows.keys()
    assert not missing, sorted(missing)
    extra = {key: rows[key] for key in sorted(rows.keys() - names)}
    return dict(passed=sum(rows[name] == 'ok' for name in names),
                ignored=sum(rows[name] == 'ignored' for name in names),
                adapter_probes=extra)


def check(c, args, env, output):
    listing = subprocess.run([*args, '--', '--list'], cwd=c.rust, env=env,
                             capture_output=True, text=True, check=True)
    return compare(listing.stdout, output)
