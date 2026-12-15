"""Repeat joined-bench binaries with alternating process order on a shared host."""
import csv
import io
import statistics
import subprocess
import sys
from pathlib import Path

workloads = {
    'timing': ('joined-solve',),
    'lane_timing': ('lane-resume', 'lane-cold'),
    'tx_timing': ('joined-append', 'joined-resize'),
    'patch_timing': ('joined-sparse', 'joined-dense'),
    'position_timing': ('joined-position',),
    'simple_timing': ('joined-fixed', 'joined-flex'),
}


def compare(default, reserved, report):
    roots = {'default': default, 'reserved': reserved}
    with report.open('x') as stream:
        writer = csv.writer(stream, delimiter='\t', lineterminator='\n')
        writer.writerow(['workload','round','build','pair','first','iterations',
                         'rust_ns','k_ns','rust_control_ns','checksum'])
        for program, modes in workloads.items():
            for mode in modes:
                changes = []
                control = []
                identity = set()
                for turn in range(6):
                    k = {}
                    rust = {}
                    order = list(roots) if turn % 2 == 0 else list(reversed(roots))
                    for build in order:
                        command = [roots[build]/program, mode]
                        output = subprocess.check_output(command, text=True)
                        rows = list(csv.DictReader(io.StringIO(output)))
                        assert len(rows) == 15
                        for i, row in enumerate(rows):
                            assert int(row['pair']) == i+1
                            assert row['first'] == ('k' if i % 2 else 'rust')
                            identity.add((row['iterations'],row['checksum']))
                            assert len(identity) == 1
                            writer.writerow([mode,turn+1,build,*row.values()])
                        k[build] = statistics.median(int(r['k_ns']) for r in rows)
                        rust[build] = statistics.median(int(r['rust_ns']) for r in rows)
                    for arm, results in [(k, changes),(rust, control)]:
                        results.append(100*(arm['reserved']/arm['default']-1))
                def summary(values):
                    return [round(f(values),2) for f in (min,statistics.median,max)]
                print(mode, summary(changes), summary(control),flush=True)


if __name__ == '__main__':
    compare(*map(Path,sys.argv[1:]))
