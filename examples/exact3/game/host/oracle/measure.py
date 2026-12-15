"""One raw pair on the same generated input sequence."""
import shutil
import subprocess


def sample(mode):
    p = subprocess.run([shutil.which('time'), '-f', '%M', './diff', mode],
                       capture_output=True, text=True, check=True)
    label, n, digest, ns = p.stdout.split()
    assert label == mode and n == "2000000"
    print(f"placement,{mode},{n},{digest},{int(ns)},{int(p.stderr)}")
    return digest


print("workload,implementation,calls,digest,ns,peak_KiB")
rust = sample("rust")
k = sample("k")
assert k == rust
