"""Compile the History oracle with the actual public, cross-file providers."""
from pathlib import Path
import os
import subprocess
import tempfile
import shutil
import re
from join import production, parts
from edges import replay as edge_cases
from replay import replay


def check_graph(core, group, work, laser):
    for provider in parts(core / 'shared'):
        # Laser requires regular siblings. Stage only the exact published modules
        # in this temporary build. There is no group-owned provider copy.
        shutil.copyfile(provider, work / provider.name)
    extra = edge_cases((group / 'oracle/edges.txt').read_text())
    extra += replay((group / 'oracle/vectors.txt').read_text())
    source = production(core, group, extra, graph=True)
    (work / 'graph.lsrk').write_text(source)
    result = subprocess.run([laser, 'test', 'graph.lsrk', '--target=native64'],
                            cwd=work, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work / 'graph.log').write_text(result.stdout)
    if result.returncode:
        print(result.stdout[:1000], result.stdout[-300:])
        result.check_returncode()
    passed, total = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed', result.stdout).groups()
    assert passed == total and int(total) > 0
    return int(passed)


if __name__ == '__main__':
    group = Path(__file__).resolve().parents[1]
    work = Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR']))
    print(work)
    print(check_graph(group.parent, group, work, os.environ['LASER']))
