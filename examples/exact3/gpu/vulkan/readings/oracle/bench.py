import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path("../oracle").resolve()))
sys.argv[1:] = []
import group
from group import S, rust

group.build()
runner = (rust/"gpu/vulkan/examples/reading/run.rs").read_text()
(S/"spans.rs").write_text(runner[runner.index("fn spans("):runner.index("/// The first frame of 24 pipelines")])
(S/"bench.rs").write_bytes(Path("oracle/bench.rs").read_bytes())
group.run(["rustc","--edition=2024","-O",S/"bench.rs","--extern",f"bridge={S}/libbridge.rlib",
           "-L",f"native={S}","-o",S/"bench"],"bench-build")
lines = ["pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,checksum"]
for i in range(9):
    samples = {}
    for name in (("rust","k") if i%2==0 else ("k","rust")):
        with subprocess.Popen([S/"bench",name],stdout=subprocess.PIPE,text=True) as p:
            _,status,usage = os.wait4(p.pid,0)
            p.returncode = os.waitstatus_to_exitcode(status)
            assert p.returncode == 0
            ns, checksum = p.stdout.read().split()
            samples[name] = ns, usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1), checksum
    r,k = samples["rust"],samples["k"]
    assert r[2] == k[2]
    lines.append(f"{i},{r[0]},{k[0]},{r[1]},{k[1]},{r[2]}")
print("\n".join(lines))
(S/"bench.csv").write_text("\n".join(lines)+"\n")
