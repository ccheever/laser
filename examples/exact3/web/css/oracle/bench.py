import json, resource, subprocess, sys
from pathlib import Path as P


def compare(work, run):
    run("rustc", "-O", "--edition=2021", "--cfg", "bench", "numbers.rs", "-L", ".", "-lstatic=webcss", "-o", "bench", cwd=work)
    p = subprocess.Popen([work/"bench"], stdout=subprocess.PIPE, text=True)
    pid, code, usage = __import__("os").wait4(p.pid, 0)
    p.returncode = code
    assert code == 0
    rows = p.stdout.read().splitlines()
    assert len({s.split()[3] for s in rows}) == 1
    result = dict(workload="css number display", columns="pair arm calls bytes elapsed_ns",
                  samples=rows, peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
    print(json.dumps(result, indent=2))
    P("baseline.json").write_text(json.dumps(result, indent=2)+"\n")
