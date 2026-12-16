"""List every fuzz test, including the normally ignored probes."""
import csv
from pathlib import Path
import re
import harness as h


def roster():
    cases = {}
    for entry in csv.DictReader(open('coverage.csv')):
        path = Path(entry['rust_path'])
        source = (h.rust/path).read_text()
        names = re.findall(r'(?m)^#\[test\]\n(?:#\[ignore[^\n]*\]\n)?fn (\w+)\(',source)
        assert len(names)==source.count('#[test]'),path
        if names:
            module='::'.join(path.relative_to(h.package/'src').with_suffix('').parts)
            for name in names:
                cases[module+'::'+name]=str(path)
    return cases


def run(label):
    return h.exercise(label,['--lib','fuzz_tests::'],roster())


if __name__=='__main__':
    print(len(roster()),flush=True)
    h.reset()
    h.prepare(False)
    print(run('observed'))
