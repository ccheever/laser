"""Apply adapters only to the disposable workspace. Preserve Rust tests verbatim."""
from pathlib import Path
import os, re, shutil, subprocess
from statistics import median


def overlay(dest):
    source = dest/"kernel/style/src"
    for name in ["position_try","ratio"]:
        path = source/(name+".rs")
        tests = path.read_text().split("#[cfg(test)]",1)[1]
        path.write_text((Path("oracle/adapter")/path.name).read_text()+"\n#[cfg(test)]"+tests)


def suites(cargo, folder, env):
    results = {}
    for package in ["exact-kernel-style","exact-svg-file"]:
        log = cargo(folder,"test","-p",package,env=env)
        rows = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out",log)
        assert rows and all(a==b==c=="0" for _,a,b,c in rows),log
        results[package] = sum(int(n) for n,*_ in rows)
        assert results[package]
    return results


def benchmark(work, cargo, env, report):
    bins = {}
    for folder in ["stock","integrated"]:
        examples = work/folder/"kernel/style/examples"
        examples.mkdir(exist_ok=True)
        shutil.copy("oracle/bench.rs",examples)
        cargo(folder,"build","-p","exact-kernel-style","--example","bench",
              env=env if folder=="integrated" else None)
        target = Path(os.environ["CARGO_TARGET_DIR"])/folder
        bins[folder] = target/"release/examples/bench"
    samples = []
    expected = None
    for n in range(9):
        order = ["stock","integrated","control"]
        order = order[n%3:]+order[:n%3]
        if n%2:
            order.reverse()
        sample = {}
        for key in order:
            p = subprocess.run(["/usr/bin/time","-l",bins.get(key,bins["stock"])],
                               text=True, capture_output=True, check=True)
            *answers, totals = p.stdout.splitlines()
            ns, checksum = map(int,totals.split())
            if expected is None:
                expected = answers,checksum
            assert expected==(answers,checksum) and len(answers)==7
            rss = int(re.search(r"(\d+)\s+maximum resident set size",p.stderr)[1])
            sample[key] = dict(ns=ns, peak_rss_bytes=rss)
        samples.append(sample)
        print(sample, flush=True)
    report.update(workload="position-try parse, canonical CSS and drop", calls=140000,
                  warmup=7000, samples=samples, outputs=expected,
                  paired_change_pct=median(100*(r["integrated"]["ns"]/r["stock"]["ns"]-1) for r in samples))
