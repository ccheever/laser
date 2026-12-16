import json, os, platform, random, statistics, subprocess, sys
from pathlib import Path

sys.path.insert(0, "../oracle")
sys.argv = [sys.argv[0]]
import group as g
g.build()
g.run(["rustc", "-O", "--edition=2024", "--crate-type=rlib", "--crate-name", "bridge",
       g.S/"abi/unit.rs", "-L", f"native={g.S}", "-lstatic=unit", "-o", g.S/"libbench.rlib"], "optimized-binding")
exe = g.S/"compare"
g.run(["rustc", "-O", "--edition=2024", "oracle/bench.rs", "--extern",
       f"bridge={g.S}/libbench.rlib", "-o", exe], "bench")
pairs = []
expected = None
for i in range(22):
    pair = {}
    for label in (["Rust", "K", "control"] if i%2 else ["K", "control", "Rust"]):
        with (g.S/"sample").open("w+") as out:
            proc = subprocess.Popen([exe, label], stdout=out)
            _,status,usage = os.wait4(proc.pid, 0)
            proc.returncode = os.waitstatus_to_exitcode(status)
            assert proc.returncode == 0
            out.seek(0)
            calls, checksum, ns, row = map(int, out.read().split())
        if expected is None:
            expected = calls, checksum, row
        assert expected == (calls, checksum, row)
        pair[label] = dict(ns=ns, rss_bytes=usage.ru_maxrss*(1 if platform.system()=="Darwin" else 1024))
    if i:
        print(pair)
        pairs.append(pair)
rng = random.Random(1187)
def summary(label):
    ratios = [p[label]["ns"]/p["Rust"]["ns"] for p in pairs]
    samples = sorted(statistics.median(rng.choices(ratios,k=len(pairs))) for _ in range(10000))
    return [samples[249], statistics.median(ratios), samples[9749]]
result = dict(workload="completion-prefix", compiler=os.environ["K_PIN"],
              host=platform.system()+" "+platform.machine(), calls=calls, checksum=checksum,
              row_bytes=row, k_over_rust=summary("K"), control_over_rust=summary("control"), pairs=pairs)
print(result["k_over_rust"],result["control_over_rust"])
Path("baseline.json").write_text(json.dumps(result,indent=2)+"\n")
