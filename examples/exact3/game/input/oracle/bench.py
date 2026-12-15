"""Capture per-child RSS with wait4 on Linux and Darwin."""
import os
from pathlib import Path
import sys
from tempfile import TemporaryFile

def sample(binary, mode):
    with TemporaryFile() as out:
        pid = os.posix_spawn(binary, [binary, mode], os.environ,
                             file_actions=[(os.POSIX_SPAWN_DUP2, out.fileno(), 1)])
        _, status, usage = os.wait4(pid, 0)
        if status:
            raise RuntimeError(f"{mode} exited with status {status}")
        out.seek(0)
        ns, count, digest = out.read().decode().split()
    rss = usage.ru_maxrss
    if sys.platform == "darwin":
        rss //= 1024
    return [ns, rss, count, digest]

if __name__ == "__main__":
    binary = str(Path(os.environ["W"]) / "bench")
    print("pair,first,rust_ns,k_ns,rust_maxrss_kib,k_maxrss_kib,events,checksum")
    for i in range(5):
        order = ["rust","k"][::1 if i % 2 == 0 else -1]
        pair = {mode: sample(binary, mode) for mode in order}
        rust, k = pair["rust"], pair["k"]
        assert rust[2:] == k[2:]
        print(i+1,order[0],rust[0],k[0],rust[1],k[1],*rust[2:],sep=",")
