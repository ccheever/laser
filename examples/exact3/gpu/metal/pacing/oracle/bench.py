import os, platform, re, shutil, subprocess
from pathlib import Path

work = Path(os.environ["TMPDIR"])
source = (Path(os.environ["RUST_TREE"])/"gpu/metal/src/pacing.rs").read_text()
body = source[source.index("pub(super) fn validate_latency"):source.index("pub(super) struct Pending")]
(work/"bench.rs").write_text(body.replace("pub(super) ", "")+Path("oracle/bench.rs").read_text())
subprocess.run(["rustc","--edition=2024","-O","bench.rs","-L",".","-lstatic=candidate","-o","bench"],cwd=work,check=True)
mac = platform.system()=="Darwin"
print("pair,first,rust_ns,k_ns,rust_peak_bytes,k_peak_bytes,accepted",flush=True)
for n in range(9):
    order = ["Rust","K"][::1 if n%2==0 else -1]
    results = {}
    for lang in order:
        run = subprocess.run([shutil.which("time"),"-l" if mac else "-v",work/"bench",lang],text=True,capture_output=True,check=True)
        elapsed, count = map(int,run.stdout.split())
        match = re.search(r"(\d+)\s+maximum resident" if mac else r"Maximum resident set size \(kbytes\): (\d+)",run.stderr)
        results[lang] = elapsed,int(match[1])*(1 if mac else 1024),count
    r,k = results["Rust"],results["K"]
    assert r[2]==k[2]==600000
    print(n,order[0],r[0],k[0],r[1],k[1],r[2],sep=",",flush=True)
