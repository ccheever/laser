"""Measure each process separately. wait4 returns KiB on Linux and bytes on Darwin."""
import os
import subprocess
import sys
import tempfile


def sample(arm, name):
    with tempfile.TemporaryFile() as output:
        with subprocess.Popen(['./'+arm, name], stdout=output) as child:
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            if child.returncode:
                raise RuntimeError((arm, name, child.returncode))
        output.seek(0)
        size, calls, digest, ns = map(int, output.read().split())
    scale = 1 if sys.platform == 'darwin' else 1024
    return (size, calls, digest), ns, usage.ru_maxrss * scale


print('workload,first,source_bytes,calls,rust_ns,k_ns,rust_peak_rss_bytes,k_peak_rss_bytes')
for name in ['shorthand', 'module', 'spaces']:
    for i in range(1 if name == 'spaces' else 5):
        order = ['stock', 'port'][::1 if i%2==0 else -1]
        results = {arm:sample(arm, name) for arm in order}
        (data,rust,rss), (other,k,peak) = results['stock'], results['port']
        assert data == other, (data, other)
        print(name, order[0], *data[:2], rust, k, rss, peak, sep=',', flush=True)
